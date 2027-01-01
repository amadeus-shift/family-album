//! Throwaway measurements for phase 0. Two real Holochain 0.7.3 conductors on one machine.
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use holo_hash::ActionHash;
use holochain::prelude::*;
use holochain::sweettest::*;
use holochain_conductor_api::conductor::NetworkConfig;
use holochain_types::prelude::DnaWasm;
use holochain_types::dna::wasm::DnaWasmHashed;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::{Duration, Instant};

const CHUNK: usize = 1_000_000;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Photo {
    sha256: [u8; 32],
    size: u64,
    chunks: Vec<ActionHash>,
    #[serde(with = "serde_bytes")]
    preview: Vec<u8>,
}

fn arg(n: usize, default: &str) -> String {
    std::env::args().nth(n).unwrap_or_else(|| default.into())
}

/// Disk use in MB, without the shared WASM cache noise being hidden.
fn disk(path: &Path) -> f64 {
    fn walk(p: &Path) -> u64 {
        std::fs::read_dir(p).map(|d| d.flatten().map(|e| {
            let m = match e.metadata() { Ok(m) => m, Err(_) => return 0 };
            if m.is_dir() { walk(&e.path()) } else { m.len() }
        }).sum()).unwrap_or(0)
    }
    walk(path) as f64 / 1e6
}

/// (RSS in MB, CPU seconds) of this process, i.e. of both conductors together.
fn usage() -> (f64, f64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status.lines().find(|l| l.starts_with("VmRSS")).unwrap()
        .split_whitespace().nth(1).unwrap().parse::<f64>().unwrap() / 1000.0;
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
    let f: Vec<&str> = stat.rsplit(')').next().unwrap().split_whitespace().collect();
    (rss, (f[11].parse::<f64>().unwrap() + f[12].parse::<f64>().unwrap()) / 100.0)
}

async fn dna() -> DnaFile {
    let dir = std::env::var("WASM_DIR").expect("WASM_DIR");
    let int = DnaWasm::from(std::fs::read(format!("{dir}/album_integrity.wasm")).unwrap());
    let coo = DnaWasm::from(std::fs::read(format!("{dir}/album.wasm")).unwrap());
    let ih = DnaWasmHashed::from_content(int.clone()).await.into_hash();
    let ch = DnaWasmHashed::from_content(coo.clone()).await.into_hash();
    let iz = IntegrityZome::new("album_integrity".into(),
        ZomeDef::Wasm(WasmZomeDef { wasm_hash: ih, dependencies: vec![] }).into());
    let cz = CoordinatorZome::new("album".into(),
        ZomeDef::Wasm(WasmZomeDef { wasm_hash: ch, dependencies: vec!["album_integrity".into()] }).into());
    SweetDnaFile::unique_from_zomes(vec![iz], vec![cz], vec![int, coo]).await.0
}

/// Production network settings unless SCHNELL=1 (test settings with 1 s gossip).
fn config() -> SweetConductorConfig {
    if std::env::var("SCHNELL").is_ok() {
        return SweetConductorConfig::standard();
    }
    let mut n = NetworkConfig::default();
    n.bootstrap_url = url2::url2!("rendezvous:");
    n.relay_url = url2::url2!("rendezvous:");
    // GOSSIP and BOOT hold JSON with single values for gossip and bootstrap, e.g. BOOT='{"backoffMaxMs":5000}'.
    let mut advanced = serde_json::Map::new();
    for (var, module) in [("GOSSIP", "k2Gossip"), ("BOOT", "coreBootstrap")] {
        if let Ok(v) = std::env::var(var) {
            advanced.insert(module.into(), serde_json::from_str(&v).unwrap());
        }
    }
    if !advanced.is_empty() {
        n.advanced = Some(advanced.into());
    }
    SweetConductorConfig::from(n)
}

struct Reader { zome: SweetZome, photos: std::collections::HashMap<ActionHash, (Photo, Vec<Option<Vec<u8>>>)>, done: usize, bytes: u64 }

impl Reader {
    /// Reads everything that has newly arrived on this node; checks finished originals.
    async fn step(&mut self, c: &SweetConductor, key: &Aes256Gcm) {
        let list: Vec<ActionHash> = c.call(&self.zome, "list_local", ()).await;
        for h in list {
            if !self.photos.contains_key(&h) {
                if let Some(p) = c.call::<_, Option<Photo>>(&self.zome, "photo_local", h.clone()).await {
                    let n = p.chunks.len();
                    self.photos.insert(h, (p, vec![None; n]));
                }
            }
        }
        for (p, got) in self.photos.values_mut() {
            if got.is_empty() { continue }
            for i in 0..p.chunks.len() {
                if got[i].is_none() {
                    match c.call::<_, Option<serde_bytes::ByteBuf>>(&self.zome, "chunk_local", p.chunks[i].clone()).await {
                        Some(b) => { self.bytes += b.len() as u64; got[i] = Some(b.into_vec()) }
                        None => break,
                    }
                }
            }
            if got.iter().all(|g| g.is_some()) {
                let mut sha = Sha256::new();
                for g in got.iter() {
                    let g = g.as_ref().unwrap();
                    sha.update(key.decrypt(Nonce::from_slice(&g[..12]), &g[12..]).expect("decrypt"));
                }
                assert_eq!(<[u8; 32]>::from(sha.finalize()), p.sha256, "checksum");
                got.clear();
                got.shrink_to_fit();
                self.done += 1;
            }
        }
    }
}

async fn write(c: &SweetConductor, z: &SweetZome, key: &Aes256Gcm, count: usize, size: usize) -> (Duration, Vec<ActionHash>) {
    let mut busy = Duration::ZERO;
    let mut hashes = vec![];
    let mut rng = rand::thread_rng();
    for _ in 0..count {
        let mut data = vec![0u8; size];
        rng.fill_bytes(&mut data);
        let t = Instant::now();
        let mut chunks = vec![];
        for part in data.chunks(CHUNK) {
            let mut nonce = [0u8; 12];
            rng.fill_bytes(&mut nonce);
            let mut out = nonce.to_vec();
            out.extend(key.encrypt(Nonce::from_slice(&nonce), part).unwrap());
            chunks.push(c.call::<_, ActionHash>(z, "add_chunk", serde_bytes::ByteBuf::from(out)).await);
        }
        let mut preview = vec![0u8; 30_000];
        rng.fill_bytes(&mut preview);
        let p = Photo { sha256: Sha256::digest(&data).into(), size: size as u64, chunks, preview };
        hashes.push(c.call::<_, ActionHash>(z, "add_photo", p).await);
        busy += t.elapsed();
    }
    (busy, hashes)
}

/// Opening one original locally: read all pieces, decrypt.
async fn open(c: &SweetConductor, z: &SweetZome, key: &Aes256Gcm, h: &ActionHash) -> Duration {
    let t = Instant::now();
    let p: Photo = c.call::<_, Option<Photo>>(z, "photo_local", h.clone()).await.unwrap();
    for ch in &p.chunks {
        let b: serde_bytes::ByteBuf = c.call::<_, Option<serde_bytes::ByteBuf>>(z, "chunk_local", ch.clone()).await.unwrap();
        key.decrypt(Nonce::from_slice(&b[..12]), &b[12..]).unwrap();
    }
    t.elapsed()
}

/// Fine sampling, independent of the reader. Stops the run above MAXRAM (MB) to protect the machine.
fn probe(path: std::path::PathBuf) {
    let max: f64 = std::env::var("MAXRAM").ok().and_then(|v| v.parse().ok()).unwrap_or(6000.0);
    std::thread::spawn(move || {
        let start = Instant::now();
        let (mut top, mut cpu0) = (0.0f64, usage().1);
        loop {
            for _ in 0..10 {
                std::thread::sleep(Duration::from_millis(500));
                top = top.max(usage().0);
                if top > max { println!("NOTBREMSE: RAM {top:.0} MB nach {:.0} s", start.elapsed().as_secs_f64()); std::process::exit(3) }
            }
            let cpu = usage().1;
            println!("  PROBE {:>4.0} s: DB B {:.0} MB, RAM {:.0} MB, Kerne {:.1}", start.elapsed().as_secs_f64(), disk(&path), top, (cpu - cpu0) / 5.0);
            cpu0 = cpu;
            top = 0.0;
        }
    });
}

/// packs <packs> <originals per pack>: one network per pack, B joins them one after the other.
async fn packs() {
    let n: usize = arg(2, "10").parse().unwrap();
    let per: usize = arg(3, "50").parse().unwrap();
    let key = Aes256Gcm::new_from_slice(&[7u8; 32]).unwrap();
    let dna = dna().await;
    let rv = SweetLocalRendezvous::new().await;
    let mut a = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
    let mut b = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
    a.setup_app("a", [&("album".to_string(), dna.clone())]).await.unwrap();
    b.setup_app("b", [&("album".to_string(), dna.clone())]).await.unwrap();
    let payload = |i: usize| CreateCloneCellPayload { role_name: "album".into(),
        modifiers: DnaModifiersOpt::none().with_network_seed(format!("p{i}")), membrane_proof: None, name: None, init_properties: None };
    for i in 0..n {
        let c = a.create_clone_cell(&"a".to_string(), payload(i)).await.unwrap();
        let z = a.get_sweet_cell(c.cell_id.clone()).unwrap().zome("album");
        write(&a, &z, &key, per, 4_000_000).await;
    }
    println!("GESCHRIEBEN {} Originale in {n} Paketen, DB A {:.0} MB, RAM {:.0} MB", n * per, disk(a.db_path()), usage().0);
    probe(b.db_path().to_path_buf());
    let t = Instant::now();
    for i in 0..n {
        let c = b.create_clone_cell(&"b".to_string(), payload(i)).await.unwrap();
        let z = b.get_sweet_cell(c.cell_id.clone()).unwrap().zome("album");
        let (done, s) = wait_for(&b, &z, &key, per, std::env::var("WARTE").ok().and_then(|v| v.parse().ok()).unwrap_or(240)).await;
        println!("PAKET {i}: {done}/{per} in {s:.0} s");
    }
    println!("FERTIG in {:.1} s, {:.1} MB/s", t.elapsed().as_secs_f64(), (n * per * 4) as f64 / t.elapsed().as_secs_f64());
}

/// transfer <count> <bytes> <late|live> <max seconds>
async fn transfer() {
    let count: usize = arg(2, "20").parse().unwrap();
    let size: usize = arg(3, "4000000").parse().unwrap();
    let live = arg(4, "late") == "live";
    let limit = Duration::from_secs(arg(5, "60").parse().unwrap());
    let total = (count * size) as f64 / 1e6;
    let key = Aes256Gcm::new_from_slice(&[7u8; 32]).unwrap();
    let dna = dna().await;
    let rv = SweetLocalRendezvous::new().await;

    let mut a = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
    let app_a = a.setup_app("a", [&dna]).await.unwrap();
    let za = app_a.cells()[0].zome("album");
    let empty = disk(a.db_path());
    let mut b = None;
    if live {
        let mut n = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
        let app = n.setup_app("b", [&dna]).await.unwrap();
        b = Some((n, app));
    }
    let t0 = Instant::now();
    let (busy, hashes) = write(&a, &za, &key, count, size).await;
    let (rss, cpu) = usage();
    println!("SCHREIBEN {count} x {:.1} MB = {total:.0} MB: {:.1} s, {:.1} MB/s | DB A {:.0} MB (leer {empty:.1}) | RAM {rss:.0} MB CPU {cpu:.0} s",
        size as f64 / 1e6, busy.as_secs_f64(), total / busy.as_secs_f64(), disk(a.db_path()));
    let mut opens = vec![];
    for h in hashes.iter().take(10) { opens.push(open(&a, &za, &key, h).await.as_millis()) }
    println!("OEFFNEN lokal, je Original (ms): {opens:?}");

    let t1 = if live { t0 } else { Instant::now() };
    let (b, app_b) = match b {
        Some(x) => x,
        None => {
            let mut n = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
            let app = n.setup_app("b", [&dna]).await.unwrap();
            (n, app)
        }
    };
    let mut r = Reader { zome: app_b.cells()[0].zome("album"), photos: Default::default(), done: 0, bytes: 0 };
    let mut last = Instant::now() - Duration::from_secs(60);
    probe(b.db_path().to_path_buf());
    let mut peak: f64 = 0.0;
    loop {
        r.step(&b, &key).await;
        let (rss, cpu) = usage();
        peak = peak.max(rss);
        if last.elapsed() > Duration::from_secs(10) || r.done == count {
            last = Instant::now();
            println!("  {:>5.0} s: {}/{count} vollstaendig, {} im Verzeichnis, {:.0} MB da | DB B {:.0} MB | RAM {rss:.0} MB CPU {cpu:.0} s",
                t1.elapsed().as_secs_f64(), r.done, r.photos.len(), r.bytes as f64 / 1e6, disk(b.db_path()));
        }
        if r.done == count { println!("FERTIG in {:.1} s, {:.1} MB/s, RAM max {peak:.0} MB", t1.elapsed().as_secs_f64(), total / t1.elapsed().as_secs_f64()); break }
        if t1.elapsed() > limit {
            let la: Vec<ActionHash> = a.call(&za, "list_local", ()).await;
            let p: Option<Photo> = b.call(&r.zome, "photo_local", hashes[0].clone()).await;
            println!("DIAGNOSE Verzeichnis bei A {}, Foto direkt bei B {}, alles integriert A {:?} B {:?}", la.len(), p.is_some(),
                a.all_ops_integrated(dna.dna_hash()).await, b.all_ops_integrated(dna.dna_hash()).await);
        }
        if t1.elapsed() > limit { println!("ABBRUCH nach {limit:?}: {}/{count}", r.done); break }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// networks <n> <idle seconds>: cost of n extra networks and of deleting one.
async fn networks() {
    let n: usize = arg(2, "30").parse().unwrap();
    let idle: u64 = arg(3, "20").parse().unwrap();
    let key = Aes256Gcm::new_from_slice(&[7u8; 32]).unwrap();
    let dna = dna().await;
    let rv = SweetLocalRendezvous::new().await;
    let mut a = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
    let app = a.setup_app("a", [&("album".to_string(), dna.clone())]).await.unwrap();
    let base = app.cells()[0].zome("album");
    let idle_cpu = |s: u64| async move { let (_, c) = usage(); tokio::time::sleep(Duration::from_secs(s)).await; let (r, d) = usage(); (r, (d - c) / s as f64 * 100.0) };
    let (r1, c1) = idle_cpu(idle).await;
    println!("1 Netz: RAM {r1:.0} MB, Leerlauf {c1:.1} % eines Kerns, Platte {:.1} MB", disk(a.db_path()));
    let t = Instant::now();
    let mut clones = vec![];
    for i in 0..n {
        clones.push(a.create_clone_cell(&"a".to_string(), CreateCloneCellPayload {
            role_name: "album".into(), modifiers: DnaModifiersOpt::none().with_network_seed(format!("n{i}")),
            membrane_proof: None, name: None, init_properties: None }).await.unwrap());
    }
    println!("{n} Netze anlegen: {:.1} s", t.elapsed().as_secs_f64());
    // First call runs init in each network, so they are really in use.
    for c in &clones {
        let z = a.get_sweet_cell(c.cell_id.clone()).unwrap().zome("album");
        let _: Vec<ActionHash> = a.call(&z, "list_local", ()).await;
    }
    let (r2, c2) = idle_cpu(idle).await;
    println!("{} Netze: RAM {r2:.0} MB, Leerlauf {c2:.1} % eines Kerns, Platte {:.1} MB", n + 1, disk(a.db_path()));
    let z = a.get_sweet_cell(clones[0].cell_id.clone()).unwrap().zome("album");
    write(&a, &z, &key, 25, 4_000_000).await;
    let before = disk(a.db_path());
    let t = Instant::now();
    let id = CloneCellId::CloneId(clones[0].clone_id.clone());
    a.call::<_, ()>(&base, "drop_network", id).await;
    println!("Netz mit 100 MB loeschen: {:.2} s, Platte {before:.0} -> {:.0} MB", t.elapsed().as_secs_f64(), disk(a.db_path()));
}

/// Waits until the node holds n complete originals; returns seconds or None.
async fn wait_for(c: &SweetConductor, z: &SweetZome, key: &Aes256Gcm, n: usize, secs: u64) -> (usize, f64) {
    let t = Instant::now();
    let mut r = Reader { zome: z.clone(), photos: Default::default(), done: 0, bytes: 0 };
    while r.done < n && t.elapsed().as_secs() < secs {
        r.step(c, key).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    (r.done, t.elapsed().as_secs_f64())
}

/// refetch: B removes an album from its device, joins again, then writes again.
async fn refetch() {
    let key = Aes256Gcm::new_from_slice(&[7u8; 32]).unwrap();
    let dna = dna().await;
    let rv = SweetLocalRendezvous::new().await;
    let mut a = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
    let mut b = SweetConductor::from_config_rendezvous(config(), rv.clone()).await;
    a.setup_app("a", [&("album".to_string(), dna.clone())]).await.unwrap();
    let app_b = b.setup_app("b", [&("album".to_string(), dna.clone())]).await.unwrap();
    let base = app_b.cells()[0].zome("album");
    let payload = || CreateCloneCellPayload { role_name: "album".into(),
        modifiers: DnaModifiersOpt::none().with_network_seed("ferien".into()), membrane_proof: None, name: None, init_properties: None };
    let ca = a.create_clone_cell(&"a".to_string(), payload()).await.unwrap();
    let za = a.get_sweet_cell(ca.cell_id.clone()).unwrap().zome("album");
    write(&a, &za, &key, 10, 4_000_000).await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    println!("ZURUECKGEHALTEN: ohne Beitritt belegt B {:.0} MB", disk(b.db_path()));
    let cb = b.create_clone_cell(&"b".to_string(), payload()).await.unwrap();
    let zb = b.get_sweet_cell(cb.cell_id.clone()).unwrap().zome("album");
    println!("B tritt bei, 10 Originale da: {:?}", wait_for(&b, &zb, &key, 10, 60).await);
    write(&b, &zb, &key, 1, 4_000_000).await;
    println!("A sieht das Bild von B: {:?}", wait_for(&a, &za, &key, 11, 40).await);
    let before = disk(b.db_path());
    b.call::<_, ()>(&base, "drop_network", CloneCellId::CloneId(cb.clone_id.clone())).await;
    println!("B loescht das Netz: {before:.0} -> {:.0} MB", disk(b.db_path()));
    // NEU=1: rejoin as a separate app with a fresh agent key instead of the old one.
    let zb = if std::env::var("NEU").is_ok() {
        let dna = dna.clone().with_network_seed("ferien".into()).await;
        let app = b.setup_app("b2", [&("album".to_string(), dna)]).await.unwrap();
        println!("selbes Netz {}, neuer Schluessel {}", app.cells()[0].dna_hash() == ca.cell_id.dna_hash(), app.agent() != app_b.agent());
        app.cells()[0].zome("album")
    } else {
        let cb = b.create_clone_cell(&"b".to_string(), payload()).await.unwrap();
        b.get_sweet_cell(cb.cell_id.clone()).unwrap().zome("album")
    };
    println!("B laedt neu, 11 Originale da: {:?}", wait_for(&b, &zb, &key, 11, 40).await);
    for n in 12..15 {
        write(&b, &zb, &key, 1, 4_000_000).await;
        println!("A sieht Bild {n} (von B): {:?}", wait_for(&a, &za, &key, n, 20).await);
    }
    write(&a, &za, &key, 1, 4_000_000).await;
    println!("B sieht Bild 15 (von A): {:?}", wait_for(&b, &zb, &key, 15, 20).await);
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    holochain_trace::test_run();
    match arg(1, "transfer").as_str() {
        "transfer" => transfer().await,
        "refetch" => refetch().await,
        "packs" => packs().await,
        "networks" => networks().await,
        x => panic!("unknown mode {x}"),
    }
}
