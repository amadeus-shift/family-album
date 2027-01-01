//! The only place that talks to Holochain. Every family and every album is an installed app of
//! its own: so each has its own key, and removing it really frees the space.
use crate::{fail, Result};
use family_album_core::{Agent, Hash};
use holochain::conductor::{config::{ConductorConfig, KeystoreConfig}, ConductorBuilder, ConductorHandle};
use holochain::prelude::*;
use holochain_conductor_api::{conductor::{ConductorTuningParams, NetworkConfig}, CellInfo};
use lair_keystore_api::config::LairServerConfigInner;
use lair_keystore_api::prelude::PwHashLimits;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_bytes::ByteBuf;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const HAPP: &[u8] = include_bytes!("../../happ/family_album.happ");
const ROLE: &str = "album";

/// Seconds to go on trying when Holochain says that it may work in a moment.
const RETRIES: u32 = 10;

/// Where devices of a family find each other.
#[derive(Clone, Debug)]
pub struct Servers {
    pub bootstrap: String,
    pub relay: String,
}

#[derive(Clone)]
pub struct Conductor(ConductorHandle, Arc<tokio::sync::Mutex<Retries>>);

/// Whom Holochain avoids, and how often we have tried all the same.
#[derive(Default)]
struct Retries {
    looked: Option<Instant>,
    offered: Option<Instant>,
    tries: HashMap<String, (usize, Instant)>,
}

/// Seconds until the next try after a lost connection.
const WAITS: [u64; 4] = [5, 15, 30, 60];
/// What nobody has confirmed is offered again after this time. Holochain would take 5 minutes.
const AGAIN: Duration = Duration::from_secs(20);
/// After being in touch that long, a device counts as reliable again.
const RELIABLE: Duration = Duration::from_secs(120);
/// The name kitsune2 gives to the mark of a device it did not reach.
const AVOIDED: &str = "root:unresponsive";

/// One network this device takes part in.
#[derive(Clone)]
pub struct Net {
    conductor: ConductorHandle,
    cell: CellId,
    pub agent: Agent,
}

#[derive(Serialize)]
struct Piece<'a> {
    #[serde(with = "serde_bytes")]
    data: &'a [u8],
    proof: Option<ActionHash>,
}

#[derive(Serialize, Deserialize)]
pub struct Confirmation {
    pub member: AgentPubKey,
    pub admin: bool,
    pub own: bool,
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
    pub proof: Option<ActionHash>,
}

#[derive(Deserialize)]
struct RawItem {
    hash: ActionHash,
    author: AgentPubKey,
    time: i64,
    content: RawContent,
}

#[derive(Deserialize)]
enum RawContent {
    Fact(ByteBuf),
    Request(ByteBuf),
    Confirmation(Confirmation),
}

/// As it lies in the network, still encrypted.
#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub hash: Hash,
    pub author: Agent,
    pub time: i64,
    pub content: Content,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Content {
    Fact(ByteBuf),
    Request(ByteBuf),
    Confirmation { member: Agent, admin: bool, own: bool, data: ByteBuf },
}

fn short(hash: &[u8]) -> [u8; 32] {
    hash.try_into().expect("a Holochain hash has 32 bytes")
}

pub fn agent(key: &AgentPubKey) -> Agent {
    short(key.get_raw_32())
}

fn action(hash: &Hash) -> ActionHash {
    ActionHash::from_raw_32(hash.to_vec())
}

/// The keystore protects weak passwords by working with 256 MB of memory at each start. Ours is
/// a random key of 256 bits, so that would only cost time.
async fn quick_keystore(dir: &Path, passphrase: Arc<Mutex<sodoken::LockedArray>>) -> Result<()> {
    let file = dir.join("lair-keystore-config.yaml");
    if !file.exists() {
        std::fs::create_dir_all(dir).map_err(fail)?;
        let config = PwHashLimits::Minimum.with_exec(|| LairServerConfigInner::new(dir, passphrase)).await.map_err(fail)?;
        std::fs::write(file, config.to_string()).map_err(fail)?;
        return Ok(());
    }
    // It remembers its full path. After the folder has moved, a copy would otherwise open the old one.
    let mut config = LairServerConfigInner::from_bytes(&std::fs::read(&file).map_err(fail)?).map_err(fail)?;
    let store = dir.join("store_file");
    if config.store_file != store {
        config.connection_url.set_path(&dir.join("socket").to_string_lossy());
        config.store_file = store;
        let part = dir.join("config.part");
        std::fs::write(&part, config.to_string()).map_err(fail)?;
        std::fs::rename(part, file).map_err(fail)?;
    }
    Ok(())
}

impl Conductor {
    pub async fn start(dir: &Path, passphrase: &[u8], servers: &Servers) -> Result<Self> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let plain = servers.relay.starts_with("http:");
        let network = NetworkConfig {
            bootstrap_url: url2::Url2::try_parse(&servers.bootstrap).map_err(fail)?,
            relay_url: url2::Url2::try_parse(&servers.relay).map_err(fail)?,
            // Measured in phase 0: small rounds bring pictures much sooner, and only asking the
            // bootstrap server often enough lets a device join an album without hanging. A round
            // only exchanges hashes; the first one in a new network often gets no answer.
            advanced: Some(serde_json::json!({
                "k2Gossip": { "initiateIntervalMs": 2000, "minInitiateIntervalMs": 2000, "initiateJitterMs": 500, "maxGossipOpBytes": 20_000_000, "maxRequestGossipOpBytes": 20_000_000, "roundTimeoutMs": 5000 },
                "coreBootstrap": { "backoffMaxMs": 5000 },
                "irohTransport": { "relayAllowPlainText": plain },
            })),
            // Connecting may take 3/8 of it: 10 seconds, so that somebody who is offline does not hold
            // up the others for long.
            request_timeout_s: 27,
            ..NetworkConfig::default()
        };
        let config = ConductorConfig {
            data_root_path: Some(dir.to_path_buf().into()),
            keystore: KeystoreConfig::LairServerInProc { lair_root: None },
            network,
            tuning_params: Some(ConductorTuningParams { min_publish_interval: Some(AGAIN), ..ConductorTuningParams::new() }),
            ..Default::default()
        };
        let passphrase = Arc::new(Mutex::new(sodoken::LockedArray::from(passphrase.to_vec())));
        quick_keystore(&dir.join("ks"), passphrase.clone()).await?;
        let conductor = ConductorBuilder::new().config(config).passphrase(Some(passphrase)).build().await.map_err(fail)?;
        Ok(Self(conductor, Default::default()))
    }

    pub async fn new_agent(&self) -> Result<AgentPubKey> {
        self.0.keystore().new_sign_keypair_random().await.map_err(fail)
    }

    /// Joins a network under a new name. `founder` belongs to family networks only.
    pub async fn join(&self, app: &str, seed: &[u8; 32], founder: Option<&Agent>, me: Option<AgentPubKey>) -> Result<Net> {
        let founder = founder.map(|f| AgentPubKey::from_raw_32(f.to_vec()));
        let properties = yaml_serde::to_value(HashMap::from([("founder", founder)])).map_err(fail)?;
        let modifiers = DnaModifiersOpt { network_seed: Some(hex(seed)), properties: Some(YamlProperties::new(properties)) };
        let settings = RoleSettings::Provisioned { membrane_proof: None, modifiers: Some(modifiers), init_properties: None };
        let payload = InstallAppPayload {
            source: AppBundleSource::Bytes(bytes::Bytes::from_static(HAPP)),
            agent_key: me,
            installed_app_id: Some(app.into()),
            network_seed: None,
            roles_settings: Some(HashMap::from([(ROLE.to_string(), settings)])),
            ignore_genesis_failure: false,
            restore_from_dht: false,
        };
        self.0.clone().install_app_bundle(payload).await.map_err(fail)?;
        self.0.clone().enable_app(app.into()).await.map_err(fail)?;
        self.net(app).await?.ok_or_else(|| fail("just installed app is missing"))
    }

    /// A network joined earlier.
    pub async fn net(&self, app: &str) -> Result<Option<Net>> {
        let Some(info) = self.0.get_app_info(&app.to_string()).await.map_err(fail)? else { return Ok(None) };
        let cell = info.cell_info.into_values().flatten().find_map(|cell| match cell {
            CellInfo::Provisioned(cell) => Some(cell.cell_id),
            _ => None,
        });
        Ok(cell.map(|cell| Net { conductor: self.0.clone(), agent: agent(cell.agent_pubkey()), cell }))
    }

    /// Takes a network with everything in it off this device.
    pub async fn leave(&self, app: &str) -> Result<()> {
        if self.net(app).await?.is_some() {
            self.0.clone().uninstall_app(&app.to_string(), true).await.map_err(fail)?;
        }
        Ok(())
    }

    /// How many bytes came from each device connected right now, and how many went to or fro in all.
    pub async fn traffic(&self) -> Result<HashMap<String, (u64, u64)>> {
        let stats = self.0.holochain_p2p().dump_network_stats().await.map_err(fail)?;
        Ok(stats.transport_stats.connections.into_iter().map(|c| (c.pub_key, (c.recv_bytes, c.recv_bytes + c.send_bytes))).collect())
    }

    /// Who was not reached once, be it for a moment in the lift, is avoided by Holochain for up to
    /// 20 minutes, even after a restart. Here it is tried again after seconds.
    pub async fn reconnect(&self) -> Result<()> {
        let mut retries = self.1.lock().await;
        if retries.looked.is_some_and(|at| at.elapsed() < Duration::from_secs(WAITS[0])) {
            return Ok(());
        }
        retries.looked = Some(Instant::now());
        let now = Timestamp::now().as_micros();
        // Who has come to us by themselves need not be avoided any longer.
        let here = self.traffic().await?;
        let mut due = HashMap::new();
        for dna in self.networks() {
            let store = self.0.peer_meta_store(&dna).map_err(fail)?;
            for (url, when) in store.as_read().get_all_by_key(AVOIDED).await.map_err(fail)? {
                let when = serde_json::from_slice::<i64>(&when).unwrap_or(0);
                let due = *due.entry(url.clone()).or_insert_with(|| {
                    let tries = retries.tries.get(&url).filter(|(_, at)| at.elapsed() < RELIABLE).map_or(0, |(tries, _)| *tries);
                    let came = url.rsplit('/').next().is_some_and(|p| here.contains_key(p));
                    let due = came || now - when >= WAITS[tries.min(WAITS.len() - 1)] as i64 * 1_000_000;
                    if due {
                        retries.tries.insert(url.clone(), (tries + 1, Instant::now()));
                    }
                    due
                });
                if due {
                    store.delete(&url, AVOIDED).await.map_err(fail)?;
                }
            }
        }
        // With the connection went all that was on its way.
        let shaky = retries.tries.values().any(|(_, at)| at.elapsed() < RELIABLE);
        if shaky && retries.offered.is_none_or(|at| at.elapsed() >= AGAIN) {
            retries.offered = Some(Instant::now());
            for cell in self.0.running_cell_ids() {
                self.0.publish_again(&cell).await.map_err(fail)?;
            }
        }
        Ok(())
    }

    /// The device has a network again: nobody is to blame for what failed without one.
    pub async fn online(&self) -> Result<()> {
        kitsune2_transport_iroh::network_changed().await;
        let mut retries = self.1.lock().await;
        for dna in self.networks() {
            let store = self.0.peer_meta_store(&dna).map_err(fail)?;
            for (url, _) in store.as_read().get_all_by_key(AVOIDED).await.map_err(fail)? {
                store.delete(&url, AVOIDED).await.map_err(fail)?;
                retries.tries.insert(url, (0, Instant::now()));
            }
        }
        (retries.looked, retries.offered) = (None, None);
        Ok(())
    }

    fn networks(&self) -> HashSet<DnaHash> {
        self.0.running_cell_ids().into_iter().map(|cell| cell.dna_hash().clone()).collect()
    }

    /// For tests: as if the connection to everybody had just broken.
    #[doc(hidden)]
    pub async fn lose_everybody(&self) -> Result<usize> {
        let mut lost = 0;
        let now = Timestamp::now().as_micros();
        for dna in self.networks() {
            let store = self.0.peer_meta_store(&dna).map_err(fail)?;
            for info in self.0.get_agent_infos(Some(vec![dna])).await.map_err(fail)? {
                let Some(url) = &info.url else { continue };
                store.put(url.as_str(), AVOIDED, now.to_string().as_bytes(), Some(now / 1_000_000 + 1200)).await.map_err(fail)?;
                lost += 1;
            }
        }
        Ok(lost)
    }

    pub async fn stop(self) {
        let _ = self.0.shutdown().await;
    }
}

impl Net {
    /// Out of reach nothing comes and nothing goes, but everything here can still be read.
    pub async fn reach(&self, reach: bool) -> Result<()> {
        let (dna, agent) = (self.cell.dna_hash().clone(), self.cell.agent_pubkey().clone());
        let network = self.conductor.holochain_p2p();
        if reach { network.join(dna, agent, None, None).await } else { network.leave(dna, agent).await }.map_err(fail)
    }

    /// The others in this network, by the name their device has in [`Conductor::traffic`].
    pub async fn others(&self) -> Result<Vec<(String, Agent)>> {
        let store = self.conductor.holochain_p2p().peer_store(self.cell.dna_hash().clone()).await.map_err(fail)?;
        let all = store.get_all().await.map_err(fail)?;
        let named = all.iter().filter_map(|a| Some((a.url.as_ref()?.peer_id()?.to_string(), a.agent.get(..32)?.try_into().ok()?)));
        Ok(named.filter(|(_, agent)| *agent != self.agent).collect())
    }

    async fn call<I: Serialize + std::fmt::Debug, O: DeserializeOwned + std::fmt::Debug>(&self, function: &str, input: I) -> Result<O> {
        let payload = ExternIO::encode(input).map_err(fail)?;
        let mut tries = 0;
        loop {
            let (nonce, expires_at) = holochain_nonce::fresh_nonce(Timestamp::now()).map_err(fail)?;
            let params = ZomeCallParams {
                provenance: self.cell.agent_pubkey().clone(),
                cell_id: self.cell.clone(),
                zome_name: "album".into(),
                fn_name: function.into(),
                cap_secret: None,
                payload: payload.clone(),
                nonce,
                expires_at,
            };
            return match self.conductor.call_zome(params).await.map_err(fail).and_then(|r| r.map_err(fail)) {
                Ok(ZomeCallResponse::Ok(out)) => out.decode().map_err(fail),
                Ok(other) => Err(fail(format!("{function}: {other:?}"))),
                // Nothing was written: something it rests on, such as a confirmation, is still on its way.
                Err(e) if tries < RETRIES && e.to_string().contains("may be retried") => {
                    tries += 1;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
                Err(e) => Err(e),
            };
        }
    }

    /// With the key this device has in this network.
    pub async fn sign(&self, words: &[u8]) -> Result<Vec<u8>> {
        let me = AgentPubKey::from_raw_32(self.agent.to_vec());
        Ok(self.conductor.keystore().sign(me, words.into()).await.map_err(fail)?.0.to_vec())
    }

    pub async fn add_piece(&self, data: &[u8], proof: Option<&Hash>) -> Result<Hash> {
        self.add("add_piece", data, proof).await
    }

    pub async fn add_fact(&self, data: &[u8], proof: Option<&Hash>) -> Result<Hash> {
        self.add("add_fact", data, proof).await
    }

    async fn add(&self, function: &str, data: &[u8], proof: Option<&Hash>) -> Result<Hash> {
        let hash: ActionHash = self.call(function, Bytes(Piece { data, proof: proof.map(action) })).await?;
        Ok(short(hash.get_raw_32()))
    }

    pub async fn add_request(&self, data: Vec<u8>) -> Result<Hash> {
        let hash: ActionHash = self.call("add_request", HashMap::from([("data", ByteBuf::from(data))])).await?;
        Ok(short(hash.get_raw_32()))
    }

    pub async fn add_confirmation(&self, member: &Agent, admin: bool, own: bool, data: Vec<u8>, proof: Option<&Hash>) -> Result<Hash> {
        let member = AgentPubKey::from_raw_32(member.to_vec());
        let hash: ActionHash = self.call("add_confirmation", Bytes(Confirmation { member, admin, own, data, proof: proof.map(action) })).await?;
        Ok(short(hash.get_raw_32()))
    }

    /// All that is known here, without asking anybody.
    pub async fn list(&self) -> Result<Vec<Hash>> {
        let all: Vec<ActionHash> = self.call("list", ()).await?;
        Ok(all.iter().map(|h| short(h.get_raw_32())).collect())
    }

    pub async fn read(&self, hashes: &[Hash]) -> Result<Vec<Item>> {
        let hashes: Vec<ActionHash> = hashes.iter().map(action).collect();
        let items: Bytes<Vec<RawItem>> = self.call("read", hashes).await?;
        Ok(items
            .0
            .into_iter()
            .map(|i| Item {
                hash: short(i.hash.get_raw_32()),
                author: agent(&i.author),
                time: i.time,
                content: match i.content {
                    RawContent::Fact(data) => Content::Fact(data),
                    RawContent::Request(data) => Content::Request(data),
                    RawContent::Confirmation(c) => Content::Confirmation { member: agent(&c.member), admin: c.admin, own: c.own, data: ByteBuf::from(c.data) },
                },
            })
            .collect())
    }

    pub async fn piece(&self, hash: &Hash) -> Result<Option<Vec<u8>>> {
        let piece: Bytes<Option<ByteBuf>> = self.call("piece", action(hash)).await?;
        Ok(piece.0.map(ByteBuf::into_vec))
    }
}

/// Keeps megabytes out of Holochain's log lines.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct Bytes<T>(T);

impl<T> std::fmt::Debug for Bytes<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("…")
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
