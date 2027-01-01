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
    assert!(view.people[0].face.is_none() && mama.view().people[1].face.is_some());
    mama.switch_to(muster).unwrap();
    assert!(mama.view().people[0].face.is_some() && mama.face(peter).is_none(), "each family has its own faces");
    assert!(mama.set_face(vec![0; 200_000]).is_err());
    mama.set_face(vec![]).unwrap();
    assert!(mama.view().people[0].face.is_none());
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
