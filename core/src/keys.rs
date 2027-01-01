//! Keys of the family and of a device.
//!
//! Family keys never travel in the clear and are not in the QR code. Each is wrapped for one
//! device with X25519 *and* ML-KEM-768: whoever breaks only one of them still learns nothing.

use crate::original::{random, Error, FamilyKey};
use crate::Agent;
use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use hkdf::Hkdf;
use ml_kem::{
    kem::{Decapsulate, Encapsulate},
    DecapsulationKey, EncapsulationKey, KeyExport, MlKem768,
};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// Tells which family key something was sealed with. Says nothing about the key.
pub type KeyId = [u8; 8];

const NONCE: usize = 12;
const KEM_CIPHERTEXT: usize = 1088;

fn derive<const N: usize>(ikm: &[u8], salt: &[u8], info: &[&[u8]]) -> Zeroizing<[u8; N]> {
    let mut out = Zeroizing::new([0; N]);
    Hkdf::<Sha256>::new(Some(salt), ikm)
        .expand_multi_info(info, out.as_mut())
        .expect("short enough for HKDF");
    out
}

fn seal_with(key: &[u8; 32], plain: &[u8], context: &[u8]) -> Result<Vec<u8>, Error> {
    let nonce: [u8; NONCE] = random()?;
    let mut out = nonce.to_vec();
    out.extend(
        Aes256Gcm::new(key.into())
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: plain,
                    aad: context,
                },
            )
            .map_err(|_| Error::Size)?,
    );
    Ok(out)
}

fn open_with(key: &[u8; 32], sealed: &[u8], context: &[u8]) -> Result<Vec<u8>, Error> {
    let (nonce, msg) = sealed.split_at_checked(NONCE).ok_or(Error::Damaged)?;
    Aes256Gcm::new(key.into())
        .decrypt(Nonce::from_slice(nonce), Payload { msg, aad: context })
        .map_err(|_| Error::Damaged)
}

impl FamilyKey {
    pub fn id(&self) -> KeyId {
        *derive(self.bytes(), b"", &[b"family-album/v1/key-id"])
    }

    /// The secret of an invitation. Everyone in the family can work it out, so it never travels.
    pub fn invitation(&self, id: &[u8; 16]) -> InviteSecret {
        InviteSecret(*derive(
            self.bytes(),
            id,
            &[b"family-album/v1/invitation"],
        ))
    }
}

/// All keys the family ever had, the current one last. Older pictures need the older ones.
#[derive(Clone, Default)]
pub struct KeyRing(Vec<FamilyKey>);

impl KeyRing {
    pub fn new(keys: Vec<FamilyKey>) -> Self {
        Self(keys)
    }

    /// True if the key was new.
    pub fn add(&mut self, key: FamilyKey) -> bool {
        let new = self.get(&key.id()).is_none();
        if new {
            self.0.push(key);
        }
        new
    }

    pub fn get(&self, id: &KeyId) -> Option<&FamilyKey> {
        self.0.iter().find(|k| k.id() == *id)
    }

    pub fn ids(&self) -> Vec<KeyId> {
        self.0.iter().map(FamilyKey::id).collect()
    }

    pub fn keys(&self) -> &[FamilyKey] {
        &self.0
    }

    /// Opens what [`seal`] made. The network and the author are bound in, so nobody can pass
    /// off the words of another member as their own or carry them into another network.
    pub fn open(&self, network: &[u8], author: &Agent, sealed: &[u8]) -> Result<Vec<u8>, Error> {
        let (id, rest) = sealed.split_first_chunk().ok_or(Error::Damaged)?;
        let key = self.get(id).ok_or(Error::UnknownKey(*id))?;
        open_with(&fact_key(key, network), rest, author)
    }
}

pub fn seal(
    key: &FamilyKey,
    network: &[u8],
    author: &Agent,
    plain: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut out = key.id().to_vec();
    out.extend(seal_with(&fact_key(key, network), plain, author)?);
    Ok(out)
}

fn fact_key(key: &FamilyKey, network: &[u8]) -> Zeroizing<[u8; 32]> {
    derive(key.bytes(), network, &[b"family-album/v1/fact"])
}

/// Known to the family and to whoever saw the QR code.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop, Serialize, Deserialize)]
pub struct InviteSecret(pub [u8; 32]);

impl std::fmt::Debug for InviteSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("InviteSecret")
    }
}

impl InviteSecret {
    pub fn seal(&self, author: &Agent, plain: &[u8]) -> Result<Vec<u8>, Error> {
        seal_with(&self.0, plain, author)
    }

    pub fn open(&self, author: &Agent, sealed: &[u8]) -> Result<Vec<u8>, Error> {
        open_with(&self.0, sealed, author)
    }
}

/// What others need to wrap something for a device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevicePublic {
    pub x25519: [u8; 32],
    #[serde(with = "serde_bytes")]
    pub ml_kem: Vec<u8>,
}

/// Never leaves the device.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct DeviceSecret {
    x25519: [u8; 32],
    ml_kem_seed: [u8; 64],
}

impl DeviceSecret {
    pub const LEN: usize = 96;

    pub fn generate() -> Result<Self, Error> {
        Ok(Self {
            x25519: random()?,
            ml_kem_seed: random()?,
        })
    }

    pub fn to_bytes(&self) -> Zeroizing<Vec<u8>> {
        Zeroizing::new([self.x25519.as_slice(), &self.ml_kem_seed].concat())
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let (x, m) = bytes.split_at_checked(32).ok_or(Error::Damaged)?;
        Ok(Self {
            x25519: x.try_into().map_err(|_| Error::Damaged)?,
            ml_kem_seed: m.try_into().map_err(|_| Error::Damaged)?,
        })
    }

    fn kem(&self) -> DecapsulationKey<MlKem768> {
        DecapsulationKey::from_seed(self.ml_kem_seed.into())
    }

    pub fn public(&self) -> DevicePublic {
        DevicePublic {
            x25519: PublicKey::from(&StaticSecret::from(self.x25519)).to_bytes(),
            ml_kem: self.kem().encapsulation_key().to_bytes().to_vec(),
        }
    }

    pub fn unwrap(&self, wrapped: &[u8]) -> Result<Vec<u8>, Error> {
        let (ephemeral, rest) = wrapped.split_first_chunk::<32>().ok_or(Error::Damaged)?;
        let (kem, sealed) = rest
            .split_at_checked(KEM_CIPHERTEXT)
            .ok_or(Error::Damaged)?;
        let own = StaticSecret::from(self.x25519);
        let x = own.diffie_hellman(&PublicKey::from(*ephemeral));
        let m = self
            .kem()
            .decapsulate(&kem.try_into().map_err(|_| Error::Damaged)?);
        let key = combine(&self.public(), ephemeral, kem, x.as_bytes(), &m);
        open_with(&key, sealed, b"")
    }
}

impl DevicePublic {
    pub fn wrap(&self, plain: &[u8]) -> Result<Vec<u8>, Error> {
        let bytes = self
            .ml_kem
            .as_slice()
            .try_into()
            .map_err(|_| Error::Damaged)?;
        let kem = EncapsulationKey::<MlKem768>::new(&bytes).map_err(|_| Error::Damaged)?;
        let (kem_text, m) = kem.encapsulate();
        let own = StaticSecret::from(random::<32>()?);
        let ephemeral = PublicKey::from(&own).to_bytes();
        let x = own.diffie_hellman(&PublicKey::from(self.x25519));
        if !x.was_contributory() {
            return Err(Error::Damaged);
        }
        let key = combine(self, &ephemeral, &kem_text, x.as_bytes(), &m);
        let mut out = ephemeral.to_vec();
        out.extend_from_slice(&kem_text);
        out.extend(seal_with(&key, plain, b"")?);
        Ok(out)
    }
}

/// Both secrets and everything both sides saw go into the key.
fn combine(
    to: &DevicePublic,
    ephemeral: &[u8],
    kem: &[u8],
    x: &[u8],
    m: &[u8],
) -> Zeroizing<[u8; 32]> {
    let secrets = Zeroizing::new([m, x].concat());
    derive(
        &secrets,
        b"",
        &[
            b"family-album/v1/wrap",
            ephemeral,
            kem,
            &to.x25519,
            &to.ml_kem,
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_device_unwraps() {
        let device = DeviceSecret::generate().unwrap();
        let wrapped = device.public().wrap(b"family key").unwrap();
        assert_eq!(device.unwrap(&wrapped).unwrap(), b"family key");
        let again = DeviceSecret::from_bytes(&device.to_bytes()).unwrap();
        assert_eq!(again.public(), device.public());
        assert_eq!(again.unwrap(&wrapped).unwrap(), b"family key");
        assert!(DeviceSecret::generate().unwrap().unwrap(&wrapped).is_err());
        for i in [0, 40, wrapped.len() - 1] {
            let mut changed = wrapped.clone();
            changed[i] ^= 1;
            assert!(device.unwrap(&changed).is_err());
        }
        assert!(device.unwrap(&wrapped[..100]).is_err());
    }

    #[test]
    fn facts_are_bound_to_author_and_network() {
        let (old, new) = (
            FamilyKey::generate().unwrap(),
            FamilyKey::generate().unwrap(),
        );
        let sealed = seal(&old, b"net", &[1; 32], b"hello").unwrap();
        let ring = KeyRing::new(vec![old, new.clone()]);
        assert_eq!(ring.open(b"net", &[1; 32], &sealed).unwrap(), b"hello");
        assert!(ring.open(b"net", &[2; 32], &sealed).is_err());
        assert!(ring.open(b"other", &[1; 32], &sealed).is_err());
        assert!(matches!(
            KeyRing::new(vec![new]).open(b"net", &[1; 32], &sealed),
            Err(Error::UnknownKey(_))
        ));
    }
}
