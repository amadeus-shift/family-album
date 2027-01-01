//! Real devices with real Holochain, talking through a bootstrap server on this computer.
use family_album_core::album::Fact as Say;
use family_album_core::family::{Fact, Rekey};
use family_album_core::ticket::Ticket;
use family_album_node::engine::{Engine, New};
use family_album_node::net::{Conductor, Servers};
use kitsune2_bootstrap_srv::{BootstrapSrv, Config};
use std::io::Cursor;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Device {
    engine: Arc<Engine>,
    conductor: Conductor,
    _dir: tempfile::TempDir,
}

async fn device(servers: &Servers) -> Device {
    let dir = tempfile::tempdir().unwrap();
    let start = Instant::now();
    let conductor = Engine::conductor(dir.path(), &[7; 32], servers).await.unwrap();
    let engine = Arc::new(Engine::start(conductor.clone(), &dir.path().join("own"), [7; 32]).await.unwrap());
    println!("start: {:?}", start.elapsed());
    Device { engine, conductor, _dir: dir }
}

/// All devices work at the same time until it is so.
async fn until(what: &str, devices: &[&Device], so: impl Fn() -> bool) {
    let start = Instant::now();
    while !so() {
        assert!(start.elapsed() < Duration::from_secs(90), "did not happen: {what}");
        futures::future::join_all(devices.iter().map(|d| d.engine.tick())).await.into_iter().for_each(|r| {
            r.unwrap();
        });
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    println!("{what}: {:?}", start.elapsed());
}

fn new(preview: u8) -> New {
    New { preview: vec![preview; 30_000], taken: 1_770_000_000, width: 4000, height: 3000, video_seconds: None, mime: "image/jpeg".into() }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_family_shares_an_album() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config { prune_interval: Duration::from_secs(60), ..Config::testing() }).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (mama, papa) = (device(&servers).await, device(&servers).await);

    mama.engine.found("Mama", "Muster").await.unwrap();
    let album = mama.engine.new_album("Tessin", None).await.unwrap();
    let photo: Vec<u8> = (0..3_456_789u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    let picture = mama.engine.add(album, Cursor::new(&photo), new(1)).await.unwrap().unwrap();
    assert_eq!(mama.engine.add(album, Cursor::new(&photo), new(1)).await.unwrap(), None, "twice the same");

    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    assert_eq!((ticket.family.as_str(), ticket.pictures, ticket.bytes), ("Muster", 1, photo.len() as u64));
    papa.engine.join(&ticket, "Papa").await.unwrap();
    until("Mama sees the request", &[&mama, &papa], || mama.engine.see(|s| s.family.asking.len() == 1)).await;
    assert!(papa.engine.see(|s| s.family.people.is_empty()), "nothing readable before being let in");
    let request = mama.engine.see(|s| s.family.asking[0].request);
    mama.engine.confirm(&request).await.unwrap();
    until("Papa is in", &[&mama, &papa], || papa.engine.see(|s| s.me().is_some())).await;
    until("Papa sees the picture", &[&mama, &papa], || papa.engine.see(|s| s.picture(&album, &picture).is_some())).await;
    until("Papa has the original", &[&mama, &papa], || papa.engine.see(|s| s.saved.complete.contains(&picture))).await;
    let papa_is = papa.engine.see(|s| s.me().unwrap());
    until("Mama knows that Papa has it", &[&mama, &papa], || mama.engine.see(|s| s.album(&album).unwrap().got[&picture].contains(&papa_is))).await;
    until("Mama sees Papa online", &[&mama, &papa], || mama.engine.see(|s| s.around.contains_key(&papa_is))).await;
    assert_eq!(papa.engine.preview(album, picture).await.unwrap().unwrap(), vec![1; 30_000]);
    assert!(papa.engine.read(album, picture, 0, u32::MAX).await.unwrap() == photo, "byte for byte");
    assert!(papa.engine.read(album, picture, 999_990, 20).await.unwrap() == photo[999_990..1_000_010]);

    // A further device of Papa, who is no admin: nothing happens before he says so.
    let tablet = device(&servers).await;
    let ticket = Ticket::read(&papa.engine.invite(true).await.unwrap()).unwrap();
    tablet.engine.join(&ticket, "Tablet").await.unwrap();
    until("Papa is asked about the tablet", &[&mama, &papa, &tablet], || papa.engine.see(|s| s.asking().count() == 1)).await;
    for _ in 0..10 {
        futures::future::join_all([&mama, &papa, &tablet].map(|d| d.engine.tick())).await.into_iter().for_each(|r| { r.unwrap(); });
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(tablet.engine.see(|s| s.me().is_none()), "let in without being asked");
    let request = papa.engine.see(|s| s.asking().next().unwrap().request);
    assert_eq!(mama.engine.see(|s| s.asking().count()), 0, "his device is nobody else's business");
    assert!(mama.engine.confirm(&request).await.is_err());
    papa.engine.confirm(&request).await.unwrap();
    until("the tablet is Papa", &[&mama, &papa, &tablet], || tablet.engine.see(|s| s.me()) == Some(papa_is)).await;
    drop(tablet);

    papa.engine.say_in(&album, Say::Comment { picture, text: "schön".into(), origin: None, answers: None, signed: None }).await.unwrap();
    until("Mama reads the comment", &[&mama, &papa], || mama.engine.see(|s| s.album(&album).unwrap().comments.len() == 1)).await;

    // An admin made later can let somebody in, although the network knows no names.
    let papa_id = papa.engine.see(|s| s.me().unwrap());
    mama.engine.set_admin(papa_id, true).await.unwrap();
    until("Papa is admin", &[&mama, &papa], || papa.engine.see(|s| s.family.admin(&papa_id))).await;
    let lina = device(&servers).await;
    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    lina.engine.join(&ticket, "Lina").await.unwrap();
    let all = [&mama, &papa, &lina];
    until("Papa sees Lina asking", &all, || papa.engine.see(|s| s.family.asking.len() == 1)).await;
    let request = papa.engine.see(|s| s.family.asking[0].request);
    papa.engine.confirm(&request).await.unwrap();
    until("Lina has everything", &all, || lina.engine.see(|s| s.saved.complete.contains(&picture))).await;

    // Off Lina's phone and back again.
    lina.engine.drop_album(album).await.unwrap();
    until("off Lina's phone", &all, || lina.engine.see(|s| s.saved.albums[&album].dropped.is_some())).await;
    assert_eq!(lina.engine.see(|s| s.saved.albums[&album].dropped.as_ref().unwrap().pictures), 1);
    lina.engine.fetch_album(album).await.unwrap();
    until("back on Lina's phone", &all, || lina.engine.see(|s| s.saved.complete.contains(&picture))).await;

    // Moving keeps who put it in, and the comment.
    let year = papa.engine.year(2026).await.unwrap();
    papa.engine.move_to(album, picture, year).await.unwrap();
    until("Lina sees it moved", &all, || {
        lina.engine.see(|s| s.album(&album).is_some_and(|a| a.pictures.is_empty()) && s.album(&year).is_some_and(|a| a.pictures.len() == 1 && a.comments.len() == 1))
    })
    .await;
    let by = lina.engine.see(|s| s.album(&year).unwrap().pictures.values().next().unwrap().by);
    assert_eq!(by, mama.engine.see(|s| s.me().unwrap()));

    // After removing somebody the others go on with a new key.
    let lina_id = lina.engine.see(|s| s.me().unwrap());
    let old = mama.engine.see(|s| s.family.key);
    let title = |title: &str| Fact::Title { album, title: title.into() };
    let called = |d: &Device| d.engine.see(|s| s.family.albums[&album].title.clone());
    lina.engine.say(title("Ticino")).await.unwrap();
    until("everybody calls it that", &all, || all.iter().all(|d| called(d) == "Ticino")).await;
    // Papa does not know of this yet; it could just as well be dated back.
    lina.engine.say(title("too late")).await.unwrap();
    papa.engine.remove(lina_id).await.unwrap();
    until("Mama has the new key", &[&mama, &papa], || mama.engine.see(|s| s.family.key != old && !s.family.active(&lina_id))).await;
    mama.engine.say(Fact::Name { name: "Mami".into() }).await.unwrap();
    until("Papa reads with the new key", &all, || papa.engine.see(|s| s.family.people.values().any(|p| p.name == "Mami"))).await;
    assert!(lina.engine.see(|s| s.family.people.values().all(|p| p.name != "Mami")), "Lina cannot read it");
    until("they heard it and leave it out", &[&mama, &papa], || [&mama, &papa].iter().all(|d| d.engine.see(|s| s.family.unheard.len() == 1))).await;
    assert!(called(&mama) == "Ticino" && called(&papa) == "Ticino", "what Papa knew still counts");
}

#[tokio::test(flavor = "multi_thread")]
async fn holding_back() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config { prune_interval: Duration::from_secs(60), ..Config::testing() }).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (mama, papa) = (device(&servers).await, device(&servers).await);
    let both = [&mama, &papa];
    mama.engine.found("Mama", "Muster").await.unwrap();
    let album = mama.engine.new_album("Tessin", None).await.unwrap();
    let first = mama.engine.add(album, Cursor::new(vec![1; 1_500_000]), new(1)).await.unwrap().unwrap();
    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    papa.engine.join(&ticket, "Papa").await.unwrap();
    until("Mama sees the request", &both, || mama.engine.see(|s| s.family.asking.len() == 1)).await;
    mama.engine.confirm(&mama.engine.see(|s| s.family.asking[0].request)).await.unwrap();
    until("Papa has the first", &both, || papa.engine.see(|s| s.saved.complete.contains(&first))).await;

    papa.engine.hold(true).await.unwrap();
    let second = mama.engine.add(album, Cursor::new(vec![2; 1_500_000]), new(2)).await.unwrap().unwrap();
    mama.engine.say(Fact::Name { name: "Mami".into() }).await.unwrap();
    until("the family stays in step", &both, || papa.engine.see(|s| s.family.people.values().any(|p| p.name == "Mami"))).await;
    for _ in 0..15 {
        papa.engine.tick().await.unwrap();
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    assert!(papa.engine.see(|s| s.picture(&album, &second).is_none()), "held back");
    assert_eq!(papa.engine.read(album, first, 0, 10).await.unwrap(), vec![1; 10], "what is here stays readable");
    papa.engine.say_in(&album, Say::Comment { picture: first, text: "schön".into(), origin: None, answers: None, signed: None }).await.unwrap();

    papa.engine.hold(false).await.unwrap();
    until("the second comes after all", &both, || papa.engine.see(|s| s.saved.complete.contains(&second))).await;
    until("and the comment leaves", &both, || mama.engine.see(|s| s.album(&album).unwrap().comments.len() == 1)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_invitation_counts_once() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config::testing()).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (mama, papa, lina) = (device(&servers).await, device(&servers).await, device(&servers).await);
    let all = [&mama, &papa, &lina];
    mama.engine.found("Mama", "Muster").await.unwrap();
    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    papa.engine.join(&ticket, "Papa").await.unwrap();
    until("Mama sees the request", &all, || mama.engine.see(|s| s.family.asking.len() == 1)).await;
    assert!(!papa.engine.see(|s| s.spent()));
    mama.engine.confirm(&mama.engine.see(|s| s.family.asking[0].request)).await.unwrap();
    until("Papa is in", &all, || papa.engine.see(|s| s.saved.waiting.is_none())).await;
    lina.engine.join(&ticket, "Lina").await.unwrap();
    until("Lina learns that she needs another one", &all, || lina.engine.see(|s| s.spent())).await;
    assert!(!papa.engine.see(|s| s.spent()) && mama.engine.see(|s| s.family.asking.is_empty()));
}

/// Somebody cancels, or scans once more, while the others are already sending.
#[tokio::test(flavor = "multi_thread")]
async fn joining_again_and_again() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config::testing()).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (mama, papa) = (device(&servers).await, device(&servers).await);
    let both = [&mama, &papa];
    mama.engine.found("Mama", "Muster").await.unwrap();
    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    for times in 1..=6 {
        papa.engine.join(&ticket, "Papa").await.unwrap();
        until("Mama sees the request", &both, || mama.engine.see(|s| s.family.asking.len() == times)).await;
    }
}

/// Holochain alone would avoid a device for 20 minutes after one broken connection.
#[tokio::test(flavor = "multi_thread")]
async fn finding_each_other_again() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config { prune_interval: Duration::from_secs(60), ..Config::testing() }).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (mama, papa) = (device(&servers).await, device(&servers).await);
    let both = [&mama, &papa];
    mama.engine.found("Mama", "Muster").await.unwrap();
    let album = mama.engine.new_album("Tessin", None).await.unwrap();
    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    papa.engine.join(&ticket, "Papa").await.unwrap();
    until("Mama sees the request", &both, || mama.engine.see(|s| s.family.asking.len() == 1)).await;
    mama.engine.confirm(&mama.engine.see(|s| s.family.asking[0].request)).await.unwrap();
    until("Papa has the album", &both, || papa.engine.see(|s| s.album(&album).is_some())).await;

    // In the beginning every device tells news about itself, which would end the avoiding at once.
    for _ in 0..15 {
        futures::future::join_all(both.iter().map(|d| d.engine.tick())).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    assert!(mama.conductor.lose_everybody().await.unwrap() > 0 && papa.conductor.lose_everybody().await.unwrap() > 0);
    let picture = mama.engine.add(album, Cursor::new(vec![3; 1_500_000]), new(3)).await.unwrap().unwrap();
    until("the picture comes all the same", &both, || papa.engine.see(|s| s.saved.complete.contains(&picture))).await;
}

/// Whoever leaves takes nothing with them that the others do not have yet.
#[tokio::test(flavor = "multi_thread")]
async fn leaving_loses_nothing() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config::testing()).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (mama, papa) = (device(&servers).await, device(&servers).await);
    let both = [&mama, &papa];
    mama.engine.found("Mama", "Muster").await.unwrap();
    let album = mama.engine.new_album("Tessin", None).await.unwrap();
    let ticket = Ticket::read(&mama.engine.invite(false).await.unwrap()).unwrap();
    papa.engine.join(&ticket, "Papa").await.unwrap();
    until("Mama sees the request", &both, || mama.engine.see(|s| s.family.asking.len() == 1)).await;
    mama.engine.confirm(&mama.engine.see(|s| s.family.asking[0].request)).await.unwrap();
    until("Papa has the album", &both, || papa.engine.see(|s| s.album(&album).is_some())).await;
    let papa_id = papa.engine.see(|s| s.me()).unwrap();

    let picture = mama.engine.add(album, Cursor::new(vec![3; 1_500_000]), new(3)).await.unwrap().unwrap();
    assert!(mama.engine.leave(None).await.is_err(), "the head has to name somebody");
    assert!(!mama.engine.leave(Some(papa_id)).await.unwrap());
    // Papa is not there: nothing may be said or forgotten yet.
    for _ in 0..3 {
        mama.engine.tick().await.unwrap();
        assert!(!mama.engine.part().await.unwrap());
    }
    assert!(mama.engine.see(|s| s.only_here() == 1 && s.family.active(&s.me().unwrap())));

    let gone = std::cell::Cell::new(false);
    for _ in 0..120 {
        futures::future::join_all(both.iter().map(|d| d.engine.tick())).await;
        if mama.engine.part().await.unwrap() {
            gone.set(true);
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert!(gone.get(), "Mama never got out");
    assert!(papa.engine.see(|s| s.saved.complete.contains(&picture) && s.family.head() == Some(papa_id) && s.family.people.values().filter(|p| p.removed.is_none()).count() == 1));
    until("Papa makes a key Mama does not know", &[&papa], || {
        let key = papa.engine.see(|s| s.family.key);
        let has = |d: &Device| d.engine.see(|s| s.saved.keys.iter().any(|k| family_album_core::original::FamilyKey::from_bytes(*k).id() == key));
        papa.engine.see(|s| !s.family.needs_new_key()) && has(&papa) && !has(&mama)
    })
    .await;
    assert!(papa.engine.leave(None).await.unwrap(), "nobody else is left to wait for");
}

/// Without the current key a device cannot say anything. It may not stay like that.
#[tokio::test(flavor = "multi_thread")]
async fn a_missing_key_is_replaced() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config::testing()).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (phone, tablet) = (device(&servers).await, device(&servers).await);
    phone.engine.found("Mama", "Muster").await.unwrap();
    let ticket = Ticket::read(&phone.engine.invite(true).await.unwrap()).unwrap();
    tablet.engine.join(&ticket, "Tablet").await.unwrap();
    let both = [&phone, &tablet];
    until("the tablet asks", &both, || phone.engine.see(|s| s.asking().count() == 1)).await;
    phone.engine.confirm(&phone.engine.see(|s| s.asking().next().unwrap().request)).await.unwrap();
    until("the tablet is in", &both, || tablet.engine.see(|s| s.me().is_some())).await;

    let gone = tablet.engine.see(|s| s.device()).unwrap();
    let nobody_has_it = Rekey { key: [9; 8], wrapped: vec![] };
    phone.engine.say(Fact::RemoveDevice { device: gone, keys: nobody_has_it, knew: None }).await.unwrap();
    until("the key is missing", &[&phone], || phone.engine.see(|s| s.family.key == [9; 8])).await;
    assert!(phone.engine.invite(true).await.is_err());
    until("there is a new one", &[&phone], || phone.engine.see(|s| s.family.key != [9; 8])).await;
    phone.engine.invite(true).await.unwrap();
}

/// Taking the family off the computer must not take it off the phone.
#[tokio::test(flavor = "multi_thread")]
async fn leaving_on_one_device_keeps_the_other() {
    let srv = tokio::task::spawn_blocking(|| BootstrapSrv::new(Config::testing()).unwrap()).await.unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let servers = Servers { bootstrap: url.clone(), relay: url };
    let (phone, pc, papa) = (device(&servers).await, device(&servers).await, device(&servers).await);
    let all = [&phone, &pc, &papa];
    phone.engine.found("Mama", "Muster").await.unwrap();
    for (d, name, own) in [(&papa, "Papa", false), (&pc, "PC", true)] {
        let ticket = Ticket::read(&phone.engine.invite(own).await.unwrap()).unwrap();
        d.engine.join(&ticket, name).await.unwrap();
        until("somebody asks", &all, || phone.engine.see(|s| s.asking().count() == 1)).await;
        phone.engine.confirm(&phone.engine.see(|s| s.asking().next().unwrap().request)).await.unwrap();
        until("they are in", &all, || d.engine.see(|s| s.inside())).await;
    }
    let mama = phone.engine.see(|s| s.me()).unwrap();
    until("the PC knows the phone", &all, || pc.engine.see(|s| s.more_devices())).await;
    assert!(!pc.engine.leave(None).await.unwrap(), "the phone has to hear of it");
    let gone = std::cell::Cell::new(false);
    for _ in 0..120 {
        futures::future::join_all(all.iter().map(|d| d.engine.tick())).await.into_iter().for_each(|r| { r.unwrap(); });
        if pc.engine.part().await.unwrap() {
            gone.set(true);
            break;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    assert!(gone.get(), "the PC never got out");
    until("the phone makes a key the PC does not know", &[&phone, &papa], || phone.engine.see(|s| !s.more_devices() && !s.family.needs_new_key())).await;
    assert!(phone.engine.see(|s| s.inside() && s.family.active(&mama) && s.family.head() == Some(mama)), "still there, and still the head");
    assert!(!pc.engine.see(|s| s.inside()));
    assert!(pc.engine.invite(true).await.is_err(), "whoever is out cannot invite");
    phone.engine.invite(true).await.unwrap();

    // The same without anybody else in the family.
    papa.engine.leave(None).await.unwrap();
    until("Papa is gone", &[&phone, &papa], || phone.engine.see(|s| s.family.people.values().filter(|p| p.removed.is_none()).count() == 1) || { futures::executor::block_on(papa.engine.part()).unwrap(); false }).await;
    let tablet = device(&servers).await;
    let ticket = Ticket::read(&phone.engine.invite(true).await.unwrap()).unwrap();
    tablet.engine.join(&ticket, "Tablet").await.unwrap();
    let both = [&phone, &tablet];
    until("the tablet asks", &both, || phone.engine.see(|s| s.asking().count() == 1)).await;
    phone.engine.confirm(&phone.engine.see(|s| s.asking().next().unwrap().request)).await.unwrap();
    until("the tablet is in", &both, || tablet.engine.see(|s| s.inside() && s.more_devices())).await;
    assert!(!tablet.engine.leave(None).await.unwrap());
    until("the tablet is out", &both, || futures::executor::block_on(tablet.engine.part()).unwrap()).await;
    until("only the phone is left", &[&phone], || phone.engine.see(|s| s.inside() && !s.more_devices())).await;
}
