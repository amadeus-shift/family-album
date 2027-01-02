//! Several families on one device, through the door the app uses.
use family_album_node::{Album, Listener, NewPicture, RoleView, View, Where};
use kitsune2_bootstrap_srv::{BootstrapSrv, Config};
use std::io::Write;
use std::os::fd::IntoRawFd;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Nobody;

impl Listener for Nobody {
    fn changed(&self) {}
}

fn until(what: &str, so: impl Fn() -> bool) {
    let start = Instant::now();
    while !so() {
        assert!(start.elapsed() < Duration::from_secs(90), "did not happen: {what}");
        std::thread::sleep(Duration::from_millis(200));
    }
    println!("{what}: {:?}", start.elapsed());
}

fn names(view: &View) -> Vec<&str> {
    view.families.iter().map(|f| f.name.as_str()).collect()
}

fn add(to: &Album, family: i64, album: Option<i64>, content: &[u8]) {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(content).unwrap();
    let new = NewPicture { preview: vec![1; 2000], taken: 1_770_000_000, width: 40, height: 30, video_seconds: None, mime: "image/jpeg".into() };
    assert!(to.add(family, album, file.reopen().unwrap().into_raw_fd(), new).unwrap());
}

fn count(view: &View) -> usize {
    view.blocks.iter().map(|b| b.pictures.len()).sum()
}

#[test]
fn several_families() {
    let srv = BootstrapSrv::new(Config { prune_interval: Duration::from_secs(60), ..Config::testing() }).unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let open = |dir: &Path| Album::open(dir.to_str().unwrap().into(), vec![7; 32], url.clone(), url.clone(), Arc::new(Nobody)).unwrap();
    let (one, two) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (mama, papa) = (open(one.path()), open(two.path()));
    assert!(mama.view().families.is_empty());

    mama.found("Mama".into(), "Muster".into(), Some(vec![1; 300])).unwrap();
    let muster = mama.view().id;
    mama.found("Anna".into(), "Wandern".into(), None).unwrap();
    let wandern = mama.view().id;
    assert_eq!(names(&mama.view()), ["Muster", "Wandern"]);
    assert_eq!((mama.view().family.as_str(), mama.view().people[0].name.as_str()), ("Wandern", "Anna"));

    // While she looks at the second one, a picture still goes where it was meant to.
    add(&mama, muster, None, b"only for the family");
    let album = mama.new_album("Rigi".into()).unwrap();
    add(&mama, wandern, Some(album), b"for the group");
    assert_eq!(count(&mama.view()), 1);

    papa.found("Papa".into(), "Arbeit".into(), None).unwrap();
    papa.join(mama.invite(false).unwrap(), "Peter".into(), Some(vec![2; 300])).unwrap();
    let view = papa.view();
    assert!(view.family == "Arbeit" && matches!(view.place, Where::Inside), "stays where he was while waiting");
    assert!(view.families[1].waiting && view.families[1].name == "Wandern");

    // The request reaches her although she looks at another family.
    mama.switch_to(muster).unwrap();
    assert_eq!(count(&mama.view()), 1);
    until("Mama sees the request", || mama.view().families[1].asking.len() == 1);
    assert!(mama.view().asking.is_empty() && mama.view().families[0].asking.is_empty());
    mama.confirm(mama.view().families[1].asking[0].id).unwrap();
    until("Papa is in", || papa.view().families[1].fresh);
    papa.switch_to(wandern).unwrap();
    until("Papa sees the picture", || count(&papa.view()) == 1);
    let view = papa.view();
    assert_eq!(view.people.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Anna", "Peter"], "nothing of the other family shows");
    let picture = view.blocks[0].pictures[0].id;
    let peter = view.people[1].id;
    until("Mama sees Peter's face", || mama.view().families[1].id == wandern && { mama.switch_to(wandern).unwrap(); mama.face(peter) == Some(vec![2; 300]) });
    assert!(mama.view().people[1].face.is_some());
    until("her picture is in the later family too", || mama.view().people[0].face.is_some());
    mama.switch_to(muster).unwrap();
    assert!(mama.view().people[0].face.is_some() && mama.face(peter).is_none(), "nobody else's face gets into another family");
    assert!(mama.set_face(vec![0; 200_000]).is_err());
    mama.set_face(vec![]).unwrap();
    for family in [wandern, muster] {
        mama.switch_to(family).unwrap();
        assert!(mama.view().people[0].face.is_none(), "taken away everywhere");
    }
    papa.switch_to(wandern).unwrap();
    until("the original is there", || papa.progress(picture).is_ok_and(|p| p.here == p.all));
    assert_eq!(papa.read(picture, 0, 100).unwrap(), b"for the group");

    // Everything is still there after a new start.
    drop(papa);
    let papa = open(two.path());
    assert_eq!((names(&papa.view()), papa.view().family.as_str()), (vec!["Arbeit", "Wandern"], "Wandern"));

    assert!(papa.view().families.iter().all(|f| !f.fresh), "both have been looked at");

    // The head gives the group another name, hands it over and is out: at once for her eyes, and
    // in truth as soon as the others know.
    mama.switch_to(wandern).unwrap();
    mama.rename_family("Bergfreunde".into()).unwrap();
    until("Papa reads the new name", || papa.view().family == "Bergfreunde");
    let peter = mama.view().people.iter().find(|p| p.name == "Peter").unwrap().id;
    assert!(mama.leave(wandern, None).is_err());
    mama.leave(wandern, Some(peter)).unwrap();
    assert_eq!(mama.view().family, "Muster");
    until("Mama is out", || names(&mama.view()) == ["Muster"]);
    until("Papa is the head", || papa.view().people.len() == 1 && matches!(papa.view().people[0].role, RoleView::Head));
    assert_eq!(count(&papa.view()), 1);
    // Papa ends the other family for everybody, thinks better of it, and does it all the same.
    papa.invite(false).unwrap();
    mama.join(papa.invite(false).unwrap(), "Anna".into(), None).unwrap();
    until("Anna is back at the door", || papa.view().asking.len() == 1);
    papa.confirm(papa.view().asking[0].id).unwrap();
    until("Anna is in again", || mama.view().families.iter().any(|f| f.fresh));
    let ends = |who: &Album| who.view().families.iter().find(|f| f.id == wandern).and_then(|f| f.ends);
    assert!(mama.dissolve(wandern).is_err(), "only the head");
    papa.dissolve(wandern).unwrap();
    assert!(papa.view().family == "Arbeit" && papa.view().families.iter().any(|f| f.leaving));
    until("Anna hears of the end", || ends(&mama) == Some(30));
    assert!(papa.stay(wandern).unwrap() && papa.view().family == "Bergfreunde");
    until("and that it goes on", || ends(&mama).is_none());
    papa.dissolve(wandern).unwrap();
    papa.forget(wandern).unwrap();
    until("gone for Papa", || names(&papa.view()) == ["Arbeit"]);
    assert_eq!(ends(&mama), Some(30), "she still has her time");
    mama.forget(wandern).unwrap();

    mama.leave(muster, None).unwrap();
    assert!(matches!(mama.view().place, Where::Outside) && mama.view().families.is_empty());

    assert_eq!((names(&papa.view()), papa.view().family.as_str()), (vec!["Arbeit"], "Arbeit"));
    assert_eq!(std::fs::read_dir(two.path()).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_str().unwrap().starts_with("own")).count(), 1);
}

/// Whatever belongs to a person is there on all their devices, without asking again.
#[test]
fn devices_of_one_person() {
    let srv = BootstrapSrv::new(Config { prune_interval: Duration::from_secs(60), ..Config::testing() }).unwrap();
    let url = format!("http://{}", srv.listen_addrs()[0]);
    let open = |dir: &Path| Album::open(dir.to_str().unwrap().into(), vec![7; 32], url.clone(), url.clone(), Arc::new(Nobody)).unwrap();
    let dirs: Vec<_> = (0..3).map(|_| tempfile::tempdir().unwrap()).collect();
    let (phone, pc, papa) = (open(dirs[0].path()), open(dirs[1].path()), open(dirs[2].path()));
    let sorted = |who: &Album| { let view = who.view(); let mut all: Vec<String> = view.families.iter().filter(|f| !f.removed).map(|f| f.name.clone()).collect(); all.sort(); all };
    let nobody_asks = |when: &str| for (on, who) in [("phone", &phone), ("PC", &pc)] {
        for f in who.view().families {
            assert!(f.asking.is_empty() && !f.waiting, "{when}, {} on the {on}: {} ask, waiting: {}", f.name, f.asking.len(), f.waiting);
        }
    };
    let family = |who: &Album, name: &str| who.view().families.iter().find(|f| f.name == name).map(|f| f.id).unwrap();

    phone.found("Mama".into(), "Wandern".into(), None).unwrap();
    add(&phone, family(&phone, "Wandern"), None, b"on the phone");
    phone.found("Mama".into(), "Muster".into(), None).unwrap();
    pc.found("Anna".into(), "Arbeit".into(), None).unwrap();
    let add_pc = || {
        phone.switch_to(family(&phone, "Muster")).unwrap();
        pc.join(phone.invite(true).unwrap(), "".into(), None).unwrap();
        until("the phone asks about the PC", || phone.view().asking.len() == 1);
        phone.confirm(phone.view().asking[0].id).unwrap();
    };
    add_pc();
    until("all three on the PC", || sorted(&pc) == ["Arbeit", "Muster", "Wandern"]);
    nobody_asks("on the PC");
    until("all three on the phone", || sorted(&phone) == ["Arbeit", "Muster", "Wandern"]);
    nobody_asks("on the phone");
    pc.switch_to(family(&pc, "Wandern")).unwrap();
    until("the picture is there, too", || count(&pc.view()) == 1);
    assert!(pc.view().people.len() == 1 && matches!(pc.view().people[0].role, RoleView::Head), "one person with two devices");
    phone.switch_to(family(&phone, "Arbeit")).unwrap();
    assert_eq!(phone.view().people.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Anna"], "the name belongs to the group");

    // Name and picture belong to the person: the last change counts, whichever device it came from.
    phone.switch_to(family(&phone, "Wandern")).unwrap();
    let profile = |who: &Album| { let view = who.view(); (view.people[0].name.clone(), who.face(view.people[0].id)) };
    for (from, to, name, face) in [(&phone, &pc, "Mami", vec![1; 300]), (&pc, &phone, "Mutti", vec![2; 300])] {
        from.set_face(face.clone()).unwrap();
        from.rename(name.into()).unwrap();
        until("the same profile on both", || profile(to) == (name.into(), Some(face.clone())) && profile(from) == profile(to));
        from.switch_to(family(from, "Muster")).unwrap();
        assert!(profile(from).1 == Some(face) && profile(from).0 != name, "the picture is the same everywhere, the name is not");
        from.switch_to(family(from, "Wandern")).unwrap();
    }

    // What is looked at on one device is not new on the other.
    papa.join({ phone.switch_to(family(&phone, "Wandern")).unwrap(); phone.invite(false).unwrap() }, "Papa".into(), None).unwrap();
    until("both devices ask about Papa", || [&phone, &pc].iter().all(|w| w.view().asking.len() == 1));
    pc.confirm(pc.view().asking[0].id).unwrap();
    until("neither asks any more", || [&phone, &pc].iter().all(|w| w.view().asking.is_empty()));
    until("Papa is in", || count(&papa.view()) == 1);
    add(&papa, papa.view().id, None, b"by Papa");
    until("Papa sees his own", || count(&papa.view()) == 2);
    let picture = papa.view().blocks[0].pictures.iter().find(|p| p.by == "Papa").unwrap().id;
    papa.comment(picture, "Schau!".into(), None).unwrap();
    let new = |who: &Album| who.view().blocks.iter().flat_map(|b| &b.pictures).filter(|p| p.new && p.said.is_some()).count();
    until("new on both", || new(&phone) == 1 && new(&pc) == 1);
    phone.seen().unwrap();
    until("seen on both", || new(&phone) == 0 && new(&pc) == 0 && pc.view().news.is_empty() && pc.view().families.iter().all(|f| f.said.is_empty() && !f.news));
    papa.comment(picture, "Und nun?".into(), None).unwrap();
    let said = |who: &Album| who.view().families.iter().map(|f| f.said.len()).sum::<usize>();
    until("a later one is new again", || said(&phone) == 1 && said(&pc) == 1);

    // Deleted on one device, out of the bin again on the other, with what was said about it.
    let wandern = |who: &Album| { who.switch_to(family(who, "Wandern")).unwrap(); who.view() };
    phone.delete(picture).unwrap();
    until("gone for all", || [&phone, &pc, &papa].iter().all(|w| count(&w.view()) == 1));
    let bin = |who: &Album| wandern(who).bin.iter().map(|b| b.pictures.len()).collect::<Vec<_>>();
    until("in the bin of whoever may bring it back", || bin(&pc) == [1] && bin(&papa) == [1]);
    assert!(pc.preview(picture).unwrap().is_some());
    pc.restore(picture).unwrap();
    until("back for all", || [&phone, &pc, &papa].iter().all(|w| count(&w.view()) == 2 && w.view().bin.is_empty() && w.comments(picture).len() == 2));
    assert_eq!(papa.read(picture, 0, 100).unwrap(), b"by Papa");

    // Later groups come as well. Taken off one device, a group stays away there and goes on elsewhere.
    pc.found("Mama".into(), "Chor".into(), None).unwrap();
    until("the new group is on the phone", || sorted(&phone).contains(&"Chor".to_owned()));
    let choir = family(&phone, "Chor");
    until("the phone knows the PC there", || { phone.switch_to(choir).unwrap(); phone.view().devices.len() == 2 });
    phone.leave(choir, None).unwrap();
    until("off the phone", || !sorted(&phone).contains(&"Chor".to_owned()));
    std::thread::sleep(Duration::from_secs(8));
    assert!(!sorted(&phone).contains(&"Chor".to_owned()) && sorted(&pc).contains(&"Chor".to_owned()));

    // A lost device is out everywhere at once, and back everywhere once it is confirmed again.
    phone.switch_to(family(&phone, "Muster")).unwrap();
    let gone = phone.view().devices.iter().find(|d| !d.this).unwrap().id;
    phone.remove_device(gone).unwrap();
    until("only the choir is left", || sorted(&pc) == ["Chor"]);
    for name in ["Muster", "Wandern", "Arbeit"] {
        phone.switch_to(family(&phone, name)).unwrap();
        assert_eq!(phone.view().devices.len(), 1, "{name}");
    }
    add_pc();
    until("back again", || sorted(&pc) == ["Arbeit", "Chor", "Muster", "Wandern"]);
    nobody_asks("back again");
}
