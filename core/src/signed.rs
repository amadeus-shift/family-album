//! Signatures with the key a device has in an album network. They go where Holochain's own do not
//! reach: into the family network, and along with what is moved to another album.

use crate::{Agent, AlbumId};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signed {
    pub seat: Agent,
    pub proof: ByteBuf,
}

impl Signed {
    pub fn good(&self, words: &[u8]) -> bool {
        good(&self.seat, words, &self.proof)
    }
}

/// Every replay looks at the same signatures again.
static LOOKED_AT: Mutex<Option<HashMap<[u8; 32], bool>>> = Mutex::new(None);
const MANY: usize = 50_000;

pub fn good(seat: &Agent, words: &[u8], proof: &[u8]) -> bool {
    let Ok(signature) = Signature::from_slice(proof) else { return false };
    let id: [u8; 32] = Sha256::new().chain_update(seat).chain_update(proof).chain_update(words).finalize().into();
    let known = |all: &mut Option<HashMap<_, _>>| all.get_or_insert_default().get(&id).copied();
    if let Some(known) = known(&mut LOOKED_AT.lock().unwrap_or_else(|e| e.into_inner())) {
        return known;
    }
    let good = VerifyingKey::from_bytes(seat).is_ok_and(|key| key.verify_strict(words, &signature).is_ok());
    let mut all = LOOKED_AT.lock().unwrap_or_else(|e| e.into_inner());
    let all = all.get_or_insert_default();
    if all.len() >= MANY {
        all.clear();
    }
    all.insert(id, good);
    good
}

/// "In this album I am that device of the family."
pub fn seat_words(album: &AlbumId, device: &Agent) -> Vec<u8> {
    [b"leporello/seat".as_slice(), album, device].concat()
}

/// "I put this picture in."
pub fn picture_words(id: &[u8; 32], checksum: &[u8; 32]) -> Vec<u8> {
    [b"leporello/picture".as_slice(), id, checksum].concat()
}

/// "I wrote this to that picture."
pub fn comment_words(picture: &[u8; 32], text: &str) -> Vec<u8> {
    [b"leporello/comment".as_slice(), picture, text.as_bytes()].concat()
}

/// To a picture or to a comment there, of which `text` is the digest.
pub fn reaction_words(picture: &[u8; 32], comment: Option<&str>, emoji: &str) -> Vec<u8> {
    let comment = comment.map_or([0; 32], |text| Sha256::digest(text).into());
    [b"leporello/reaction".as_slice(), picture, &comment, emoji.as_bytes()].concat()
}
