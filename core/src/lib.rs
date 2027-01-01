//! Core of Family Album: everything that does not depend on Holochain or Android.
#![forbid(unsafe_code)]

pub mod album;
pub mod family;
pub mod keys;
pub mod original;
pub mod own;
pub mod signed;
pub mod ticket;
pub mod timeline;

/// A device, by the public key it signs with in Holochain.
pub type Agent = [u8; 32];
/// Something said in a network.
pub type Hash = [u8; 32];
/// A person is known by their first device and stays the same on every further one.
pub type PersonId = Agent;
pub type AlbumId = [u8; 16];
