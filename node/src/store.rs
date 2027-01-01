//! What this device keeps besides Holochain. Secrets lie on disk only encrypted, with a key that
//! Android's keystore guards.
use crate::net::Item;
use crate::{fail, Result};
use family_album_core::family::{decode, encode};
use family_album_core::keys::InviteSecret;
use family_album_core::own::Seen;
use family_album_core::{Agent, AlbumId, Hash};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    /// Secret half of the keys others wrap things with for this device.
    #[serde(with = "serde_bytes")]
    pub device: Vec<u8>,
    pub family: Option<Place>,
    pub keys: Vec<[u8; 32]>,
    pub waiting: Option<Waiting>,
    pub albums: BTreeMap<AlbumId, AlbumPlace>,
    /// Pictures whose pieces are all here.
    pub complete: BTreeSet<Hash>,
    /// Everything that arrived until then has been seen.
    pub seen: i64,
    pub seen_texts: BTreeSet<Hash>,
    /// The person has looked at this family since being let in.
    pub visited: bool,
    /// Since when the person wants to be out of here. Goes on until the others have everything.
    pub leaving: Option<i64>,
    /// When this device learned that the family is about to end. Clocks elsewhere may be wrong.
    pub ends_since: Option<i64>,
    /// Not to wait for the end, only until the others know.
    pub hurry: bool,
    /// The own picture, chosen before this person was let in. It goes out as soon as they are.
    pub face: Option<serde_bytes::ByteBuf>,
    /// Which of the colours tells this family from the others on this device.
    pub shade: Option<u32>,
    /// What was looked at here, for the other devices of this person.
    pub looked: Seen,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Place {
    pub app: String,
    pub seed: [u8; 32],
    pub founder: Agent,
}

/// Asked to be let in, no answer yet.
#[derive(Clone, Serialize, Deserialize)]
pub struct Waiting {
    pub family: String,
    pub name: String,
    pub invite: [u8; 16],
    pub secret: InviteSecret,
    pub asked: bool,
    /// As a further device of the inviting person.
    #[serde(default)]
    pub own: bool,
    #[serde(default)]
    pub since: i64,
    /// Comes from another device of the same person, see `family_album_core::own`. Nobody is bothered with it.
    #[serde(default)]
    pub token: Option<InviteSecret>,
}

/// This device among those of the same person.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    pub id: [u8; 16],
    /// All families that are or were here.
    pub had: BTreeSet<[u8; 32]>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AlbumPlace {
    /// Grows with every return, because each needs a key of its own.
    pub times: u32,
    pub joined: bool,
    /// Has told the family its key there, signed with that key.
    pub signed: bool,
    /// The user wants it off this phone; happens once another device promises to keep it.
    pub dropping: bool,
    pub dropped: Option<Dropped>,
}

/// Enough to show an album that is no longer on this phone.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Dropped {
    pub first: i32,
    pub last: i32,
    pub pictures: u32,
    pub bytes: u64,
    #[serde(with = "serde_bytes")]
    pub cover: Vec<u8>,
}

/// An item and when it got here.
#[derive(Clone, Serialize, Deserialize)]
pub struct Arrived {
    pub item: Item,
    pub at: i64,
}

pub struct Store {
    dir: PathBuf,
    key: InviteSecret,
    /// The app and the work in the background both save, never at the same moment.
    writing: std::sync::Mutex<()>,
}

const CONTEXT: &Agent = b"family-album/v1/state-on-disk/ok";

impl Store {
    /// `key` is known to Android's keystore only.
    pub fn new(dir: &Path, key: [u8; 32]) -> Result<Self> {
        std::fs::create_dir_all(dir).map_err(fail)?;
        Ok(Self { dir: dir.into(), key: InviteSecret(key), writing: Default::default() })
    }

    pub fn load(&self) -> Result<Saved> {
        self.read("state")
    }

    /// `now` is only looked at when it is this one's turn, so that the last one to write has the latest.
    pub fn save(&self, now: impl FnOnce() -> Saved) -> Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(|e| e.into_inner());
        self.write("state", &now())
    }

    pub fn read<T: Default + for<'a> Deserialize<'a>>(&self, name: &str) -> Result<T> {
        match std::fs::read(self.dir.join(name)) {
            Ok(bytes) => decode(&self.key.open(CONTEXT, &bytes).map_err(fail)?).map_err(fail),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
            Err(e) => Err(fail(e)),
        }
    }

    /// Either the old or the new state is on disk, never half of one.
    pub fn write<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        let bytes = self.key.seal(CONTEXT, &encode(value)).map_err(fail)?;
        let new = self.dir.join(format!("{name}.new"));
        let mut file = std::fs::File::create(&new).map_err(fail)?;
        file.write_all(&bytes).and_then(|()| file.sync_all()).map_err(fail)?;
        std::fs::rename(new, self.dir.join(name)).map_err(fail)
    }

    fn items_file(&self, app: &str) -> PathBuf {
        self.dir.join(format!("{app}.items"))
    }

    /// A copy of what lies in Holochain, so that the timeline is there at once. Whatever cannot
    /// be read is fetched from there again.
    pub fn items(&self, app: &str) -> Vec<Arrived> {
        let bytes = std::fs::read(self.items_file(app)).unwrap_or_default();
        let mut rest = bytes.as_slice();
        let mut items = Vec::new();
        while let Some((len, tail)) = rest.split_first_chunk::<4>() {
            let Some((item, tail)) = tail.split_at_checked(u32::from_le_bytes(*len) as usize) else { break };
            rest = tail;
            items.extend(decode(item));
        }
        if !rest.is_empty() {
            // The app ended while writing: write the readable part anew.
            let _ = std::fs::remove_file(self.items_file(app));
            let _ = self.add_items(app, &items);
        }
        items
    }

    pub fn add_items(&self, app: &str, items: &[Arrived]) -> Result<()> {
        let mut out = Vec::new();
        for item in items {
            let bytes = encode(item);
            out.extend((bytes.len() as u32).to_le_bytes());
            out.extend(bytes);
        }
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(self.items_file(app)).map_err(fail)?;
        file.write_all(&out).map_err(fail)
    }

    pub fn forget_items(&self, app: &str) {
        let _ = std::fs::remove_file(self.items_file(app));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_save_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), [1; 32]).unwrap();
        let last = std::sync::atomic::AtomicI64::new(0);
        std::thread::scope(|all| {
            for _ in 0..8 {
                all.spawn(|| {
                    for _ in 0..40 {
                        last.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        store.save(|| Saved { seen: last.load(std::sync::atomic::Ordering::SeqCst), ..Saved::default() }).unwrap();
                    }
                });
            }
        });
        assert_eq!(store.load().unwrap().seen, 320, "the latest one stays");
    }
}
