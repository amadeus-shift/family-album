//! Works out what is in one album from what was said in its network.

use crate::family::Family;
use crate::keys::KeyId;
use crate::original::Header;
use crate::{Agent, AlbumId, Hash, PersonId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    /// Which family key it is encrypted with.
    pub key: KeyId,
    pub header: Header,
    pub checksum: [u8; 32],
    /// Where the encrypted pieces are.
    pub pieces: Vec<Hash>,
    /// Small encrypted picture for the grid, with its header.
    pub preview: (Header, Hash),
    /// Seconds since 1970 as shown by a clock where it was taken.
    pub taken: i64,
    pub width: u32,
    pub height: u32,
    pub video_seconds: Option<u32>,
    pub mime: String,
    /// Set if it was moved here: who put it in originally and since when it is there.
    pub origin: Option<(PersonId, i64)>,
}

/// Written in an album network. Unknown ones of later versions are skipped when reading.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fact {
    Picture(Box<Picture>),
    Delete { picture: Hash },
    /// The same picture now lies in another album.
    Moved { picture: Hash, to: AlbumId, checksum: [u8; 32] },
    /// `origin` is set if the comment moved along with its picture.
    Comment { picture: Hash, text: String, origin: Option<(PersonId, i64)>, answers: Option<Hash> },
    Uncomment { comment: Hash },
    /// Only by whoever wrote it.
    Edit { comment: Hash, text: String },
    /// To a picture or a comment; one for each person, empty takes it away.
    React { to: Hash, emoji: String, origin: Option<PersonId> },
    /// For the album or one of its days. Empty takes it away.
    Text { day: Option<i32>, text: String },
    Cover { picture: Hash },
    /// The originals of these are completely on this device.
    Got { pictures: Vec<Hash> },
}

#[derive(Clone, Debug)]
pub struct Item {
    pub hash: Hash,
    pub author: Agent,
    pub time: i64,
    pub fact: Fact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub picture: Picture,
    pub by: PersonId,
    pub since: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    pub hash: Hash,
    pub picture: Hash,
    pub by: PersonId,
    pub time: i64,
    pub text: String,
    pub edited: bool,
    /// Came along with its picture from another album.
    pub moved: bool,
    /// The comment this one answers.
    pub answers: Option<Hash>,
}

/// Longer than any single emoji, far too short for a text.
const EMOJI: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub text: String,
    pub by: PersonId,
    pub time: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contents {
    pub pictures: BTreeMap<Hash, Shown>,
    pub comments: Vec<Comment>,
    /// To pictures and comments.
    pub reactions: BTreeMap<Hash, BTreeMap<PersonId, String>>,
    /// All versions, oldest first; the last one counts. `None` is the text of the album.
    pub texts: BTreeMap<Option<i32>, Vec<Text>>,
    pub cover: Option<Hash>,
    /// Who has the original, or had it before taking the album off their phone.
    pub got: BTreeMap<Hash, BTreeSet<PersonId>>,
    /// Pictures that wait for their arrival in another album.
    pub moved: Vec<(Hash, AlbumId, [u8; 32])>,
}

impl Contents {
    pub fn replay(family: &Family, mut items: Vec<Item>) -> Self {
        items.sort_by_key(|i| (i.time, i.hash));
        let mut all = Self::default();
        let mut deleted: Vec<(Hash, PersonId)> = Vec::new();
        let mut uncommented: Vec<(Hash, PersonId)> = Vec::new();
        let mut edits: Vec<(Hash, PersonId, String)> = Vec::new();
        for item in items {
            let Some(me) = family.speaker(&item.author, item.time) else { continue };
            match item.fact {
                Fact::Picture(picture) => {
                    let (by, since) = picture.origin.unwrap_or((me, item.time));
                    all.got.entry(item.hash).or_default().insert(me);
                    all.pictures.insert(item.hash, Shown { picture: *picture, by, since });
                }
                Fact::Delete { picture } => deleted.push((picture, me)),
                Fact::Moved { picture, to, checksum } => all.moved.push((picture, to, checksum)),
                Fact::Comment { picture, text, origin, answers } => {
                    let (by, time) = origin.unwrap_or((me, item.time));
                    all.comments.push(Comment { hash: item.hash, picture, by, time, text, edited: false, moved: origin.is_some(), answers });
                }
                Fact::Uncomment { comment } => uncommented.push((comment, me)),
                Fact::Edit { comment, text } => edits.push((comment, me, text)),
                Fact::React { to, emoji, origin } => {
                    let all = all.reactions.entry(to).or_default();
                    let by = origin.unwrap_or(me);
                    if emoji.is_empty() {
                        all.remove(&by);
                    } else if emoji.len() <= EMOJI {
                        all.insert(by, emoji);
                    }
                }
                Fact::Text { day, text } => {
                    all.texts.entry(day).or_default().push(Text { text, by: me, time: item.time });
                }
                Fact::Cover { picture } => all.cover = Some(picture),
                Fact::Got { pictures } => pictures.into_iter().for_each(|p| {
                    all.got.entry(p).or_default().insert(me);
                }),
            }
        }
        // Judged at the end, since a picture may arrive later than its deletion by a wrong clock.
        for (picture, me) in deleted {
            if all.pictures.get(&picture).is_some_and(|p| p.by == me || family.admin(&me)) {
                all.pictures.remove(&picture);
            }
        }
        all.comments.retain(|c| !uncommented.iter().any(|(hash, me)| *hash == c.hash && (c.by == *me || family.admin(me))));
        for (comment, me, text) in edits {
            if let Some(c) = all.comments.iter_mut().find(|c| c.hash == comment && c.by == me) {
                (c.text, c.edited) = (text, true);
            }
        }
        all.once();
        all.comments.retain(|c| all.pictures.contains_key(&c.picture));
        let comments: BTreeSet<Hash> = all.comments.iter().map(|c| c.hash).collect();
        all.comments.iter_mut().for_each(|c| c.answers = c.answers.filter(|a| comments.contains(a)));
        all.reactions.retain(|to, who| !who.is_empty() && (all.pictures.contains_key(to) || comments.contains(to)));
        all.got.retain(|p, _| all.pictures.contains_key(p));
        all.comments.sort_by_key(|c| (c.time, c.hash));
        all.cover = all.cover.filter(|c| all.pictures.contains_key(c));
        all
    }

    /// The same file put in twice is shown once, the first one. Its comments come together.
    fn once(&mut self) {
        let mut order: Vec<(i64, Hash, [u8; 32])> = self.pictures.iter().map(|(h, s)| (s.since, *h, s.picture.checksum)).collect();
        order.sort_unstable();
        let mut first: BTreeMap<[u8; 32], Hash> = BTreeMap::new();
        for (_, hash, checksum) in order {
            let kept = *first.entry(checksum).or_insert(hash);
            if kept != hash {
                self.pictures.remove(&hash);
                let got = self.got.remove(&hash).unwrap_or_default();
                self.got.entry(kept).or_default().extend(got);
                for (who, emoji) in self.reactions.remove(&hash).unwrap_or_default() {
                    self.reactions.entry(kept).or_default().entry(who).or_insert(emoji);
                }
                self.comments.iter_mut().filter(|c| c.picture == hash).for_each(|c| c.picture = kept);
                if self.cover == Some(hash) {
                    self.cover = Some(kept);
                }
            }
        }
    }

    pub fn checksums(&self) -> BTreeSet<[u8; 32]> {
        self.pictures.values().map(|p| p.picture.checksum).collect()
    }

    /// Hides pictures that have really arrived in the album they were moved to.
    pub fn let_go(&mut self, arrived: impl Fn(&AlbumId, &[u8; 32]) -> bool) {
        for (picture, to, checksum) in std::mem::take(&mut self.moved) {
            let same = self.pictures.get(&picture).is_some_and(|p| p.picture.checksum == checksum);
            if same && arrived(&to, &checksum) {
                self.pictures.remove(&picture);
            } else if same {
                self.moved.push((picture, to, checksum));
            }
        }
    }
}
