//! The device at home that is always on: it keeps a copy of everything and passes it on, so that
//! two phones of a family need not be awake at the same time. It shows no pictures.
//!
//! `leporello <invitation>` joins, with the text of an invitation or a picture of its code.
//! `leporello` alone runs until it is stopped.

use family_album_node::{read_ticket, Album, Listener, View, Where};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};
use std::time::Duration;

const BOOTSTRAP: &str = "https://relay2.volla.tech";
const RELAY: &str = "https://iroh-relay.volla.tech";

struct Bell(mpsc::SyncSender<()>);

impl Listener for Bell {
    fn changed(&self) {
        let _ = self.0.try_send(());
    }
}

/// Everything said to a person, in German or English.
fn say(german: bool, de: String, en: String) {
    println!("{}", if german { de } else { en });
}

fn home() -> Result<PathBuf, String> {
    let given = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    let base = given.or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share")));
    Ok(base.ok_or("HOME is not set")?.join("leporello"))
}

/// The key for everything on this disk. Readable by this user only.
fn key(dir: &Path) -> Result<Vec<u8>, String> {
    let file = dir.join("key");
    if let Ok(key) = std::fs::read(&file) {
        return if key.len() == 32 { Ok(key) } else { Err(format!("{} is damaged", file.display())) };
    }
    let mut key = [0; 32];
    getrandom::fill(&mut key).map_err(|e| e.to_string())?;
    // Under its final name only once it is complete.
    let part = dir.join("key.part");
    let mut out = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&part).map_err(|e| e.to_string())?;
    out.write_all(&key).and_then(|_| out.sync_all()).and_then(|_| std::fs::rename(&part, &file)).map_err(|e| e.to_string())?;
    Ok(key.to_vec())
}

/// The text of an invitation as it is, or read from a picture of its code.
fn code(given: &str) -> Result<String, String> {
    if !Path::new(given).is_file() {
        return Ok(given.trim().into());
    }
    let picture = image::open(given).map_err(|e| e.to_string())?.to_luma8();
    let mut picture = rqrr::PreparedImage::prepare(picture);
    let found = picture.detect_grids().into_iter().find_map(|g| g.decode().ok());
    found.map(|(_, text)| text).ok_or_else(|| "no code in this picture".into())
}

/// Pictures completely here, and all there are.
fn stock(album: &Album, view: &View) -> (usize, usize) {
    let all: Vec<i64> = view.blocks.iter().flat_map(|b| b.pictures.iter().map(|p| p.id)).collect();
    let here = all.iter().filter(|p| album.progress(**p).is_ok_and(|p| p.here == p.all)).count();
    (here, all.len())
}

fn run() -> Result<(), String> {
    let german = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).is_some_and(|v| v.starts_with("de"));
    let given = std::env::args().nth(1).map(|a| code(&a)).transpose()?;
    if given.as_ref().is_some_and(|c| read_ticket(c.clone()).is_none()) {
        return Err(if german { "Das ist keine Einladung von Leporello." } else { "This is not an invitation of Leporello." }.into());
    }
    let dir = home()?;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(|e| e.to_string())?;
    // Two at once would ruin the data.
    let lock = std::fs::OpenOptions::new().write(true).create(true).truncate(false).mode(0o600).open(dir.join("lock")).map_err(|e| e.to_string())?;
    if lock.try_lock().is_err() {
        return Err(if german { "Leporello läuft schon." } else { "Leporello is running already." }.into());
    }
    let server = |name: &str, usual: &str| std::env::var(name).unwrap_or_else(|_| usual.into());
    let (bell, rings) = mpsc::sync_channel(1);
    let album = Album::open(
        dir.join("data").to_string_lossy().into(), key(&dir)?,
        server("LEPORELLO_BOOTSTRAP", BOOTSTRAP), server("LEPORELLO_RELAY", RELAY), Arc::new(Bell(bell)),
    ).map_err(|e| e.to_string())?;
    album.pace(2_000);
    if let Some(code) = given {
        // Only matters for an invitation to another person, not for a further device.
        let name = std::env::args().nth(2).unwrap_or_else(|| if german { "Zuhause" } else { "Home" }.into());
        album.join(code, name).map_err(|e| e.to_string())?;
    }
    let mut last = String::new();
    loop {
        let view = album.view();
        let (here, all) = stock(&album, &view);
        let family = &view.family;
        let (de, en) = match &view.place {
            Where::Outside => return Err(if german { "Noch in keiner Familie. Aufruf: leporello <Einladung oder Bild davon>" } else { "Not in a family yet. Usage: leporello <invitation or a picture of it>" }.into()),
            Where::Waiting { spent: true, .. } => {
                // Otherwise a new invitation would have to wait beside the old one.
                view.families.iter().filter(|f| f.spent).try_for_each(|f| album.forget(f.id)).map_err(|e| e.to_string())?;
                return Err(if german { "Diese Einladung ist schon benutzt. Bitte eine neue holen." } else { "This invitation is already used. Please get a new one." }.into());
            }
            Where::Waiting { family, .. } => (format!("Warte auf die Bestätigung in «{family}» …"), format!("Waiting to be confirmed in “{family}” …")),
            Where::Removed => return Err(if german { "Dieses Gerät wurde aus der Familie entfernt." } else { "This device was removed from the family." }.into()),
            Where::Inside => (format!("«{family}»: {here} von {all} Bildern hier"), format!("“{family}”: {here} of {all} pictures here")),
        };
        if de != last {
            say(german, de.clone(), en);
            last = de;
        }
        let _ = rings.recv_timeout(Duration::from_secs(30));
        // Counting asks for every picture, and nobody is watching.
        std::thread::sleep(Duration::from_secs(2));
    }
}

fn main() -> std::process::ExitCode {
    // For looking into it: RUST_LOG=info
    if std::env::var_os("RUST_LOG").is_some() {
        let _ = holochain_trace::init_fmt(holochain_trace::Output::Log);
    }
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            std::process::ExitCode::FAILURE
        }
    }
}
