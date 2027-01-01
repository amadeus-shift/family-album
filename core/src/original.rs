//! Splits an original into encrypted pieces and puts it back together, byte for byte.
//!
//! Every original gets a random id and, derived from it, its own key. Therefore the piece
//! number can serve as nonce: a key/nonce pair never repeats. Position and total number are
//! authenticated, so pieces cannot be swapped, dropped or mixed between originals.

use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Plain bytes per piece. Holochain allows 4 MB per entry.
pub const PIECE_LEN: usize = 1_000_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The system could not provide random numbers.
    Random,
    /// An empty file, or one with more than `u32::MAX` pieces.
    Size,
    /// Sealed with a family key this device does not have (yet).
    UnknownKey([u8; 8]),
    /// Wrong key, or the piece was changed or belongs elsewhere.
    Damaged,
}

/// The secret all members of a family share.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct FamilyKey([u8; 32]);

impl FamilyKey {
    pub fn generate() -> Result<Self, Error> {
        random().map(Self)
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Only to be stored encrypted or to be wrapped for another device.
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// What has to be known to read an original again. Contains no secret.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Header {
    pub id: [u8; 32],
    pub len: u64,
    pub pieces: u32,
}

impl Header {
    pub fn new(len: u64) -> Result<Self, Error> {
        let pieces = u32::try_from(len.div_ceil(PIECE_LEN as u64)).map_err(|_| Error::Size)?;
        if pieces == 0 {
            return Err(Error::Size);
        }
        Ok(Self {
            id: random()?,
            len,
            pieces,
        })
    }

    /// Whether the length fits the number of pieces.
    pub fn sound(&self) -> bool {
        self.pieces > 0 && self.len.div_ceil(PIECE_LEN as u64) == u64::from(self.pieces)
    }

    fn piece_len(&self, index: u32) -> u64 {
        let start = u64::from(index) * PIECE_LEN as u64;
        self.len.saturating_sub(start).min(PIECE_LEN as u64)
    }
}

/// Encrypts and decrypts the pieces of one original.
pub struct PieceCipher {
    cipher: Aes256Gcm,
    header: Header,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl PieceCipher {
    pub fn new(family: &FamilyKey, header: Header) -> Self {
        let mut key = [0u8; 32];
        Hkdf::<Sha256>::new(Some(&header.id), &family.0)
            .expand(b"family-album/v1/original", &mut key)
            .expect("32 bytes is a valid HKDF length");
        let cipher = Aes256Gcm::new(&key.into());
        key.zeroize();
        Self { cipher, header }
    }

    pub fn seal(&self, index: u32, plain: &[u8]) -> Result<Vec<u8>, Error> {
        self.check(index, plain.len())?;
        self.cipher
            .encrypt(
                &nonce(index),
                Payload {
                    msg: plain,
                    aad: &self.context(),
                },
            )
            .map_err(|_| Error::Size)
    }

    pub fn open(&self, index: u32, sealed: &[u8]) -> Result<Vec<u8>, Error> {
        let plain = self
            .cipher
            .decrypt(
                &nonce(index),
                Payload {
                    msg: sealed,
                    aad: &self.context(),
                },
            )
            .map_err(|_| Error::Damaged)?;
        self.check(index, plain.len()).map_err(|_| Error::Damaged)?;
        Ok(plain)
    }

    fn check(&self, index: u32, len: usize) -> Result<(), Error> {
        let fits = index < self.header.pieces && len as u64 == self.header.piece_len(index);
        fits.then_some(()).ok_or(Error::Size)
    }

    fn context(&self) -> [u8; 12] {
        let mut out = [0; 12];
        out[..8].copy_from_slice(&self.header.len.to_be_bytes());
        out[8..].copy_from_slice(&self.header.pieces.to_be_bytes());
        out
    }
}

/// Checksum over the whole original.
#[derive(Default)]
pub struct Checksum(Sha256);

impl Checksum {
    pub fn update(&mut self, part: &[u8]) {
        self.0.update(part);
    }

    pub fn finish(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

/// Checksum over parts that are all at hand.
pub fn checksum<'a>(pieces: impl IntoIterator<Item = &'a [u8]>) -> [u8; 32] {
    let mut sum = Checksum::default();
    pieces.into_iter().for_each(|p| sum.update(p));
    sum.finish()
}

fn nonce(index: u32) -> Nonce<aes_gcm::aead::consts::U12> {
    let mut out = [0u8; 12];
    out[8..].copy_from_slice(&index.to_be_bytes());
    out.into()
}

pub fn random<const N: usize>() -> Result<[u8; N], Error> {
    let mut out = [0; N];
    getrandom::fill(&mut out).map_err(|_| Error::Random)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sealed(len: usize) -> (Vec<u8>, PieceCipher, Vec<Vec<u8>>) {
        let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        let cipher = PieceCipher::new(
            &FamilyKey::from_bytes([7; 32]),
            Header::new(len as u64).unwrap(),
        );
        let pieces = data
            .chunks(PIECE_LEN)
            .enumerate()
            .map(|(i, p)| cipher.seal(i as u32, p).unwrap())
            .collect();
        (data, cipher, pieces)
    }

    #[test]
    fn original_comes_back_unchanged() {
        for len in [
            1,
            PIECE_LEN - 1,
            PIECE_LEN,
            PIECE_LEN + 1,
            2 * PIECE_LEN + 345,
        ] {
            let (data, cipher, pieces) = sealed(len);
            assert_eq!(pieces.len(), len.div_ceil(PIECE_LEN));
            let open: Vec<_> = pieces
                .iter()
                .enumerate()
                .map(|(i, p)| cipher.open(i as u32, p).unwrap())
                .collect();
            assert_eq!(open.concat(), data);
            assert_eq!(
                checksum(open.iter().map(Vec::as_slice)),
                checksum([data.as_slice()])
            );
        }
    }

    #[test]
    fn changed_or_swapped_pieces_are_refused() {
        let (_, cipher, mut pieces) = sealed(3 * PIECE_LEN);
        assert_eq!(cipher.open(0, &pieces[1]), Err(Error::Damaged));
        assert_eq!(cipher.open(3, &pieces[0]), Err(Error::Damaged));
        pieces[0][10] ^= 1;
        assert_eq!(cipher.open(0, &pieces[0]), Err(Error::Damaged));
    }

    #[test]
    fn other_family_other_original_or_other_length_cannot_read() {
        let (_, cipher, pieces) = sealed(PIECE_LEN);
        let family = FamilyKey::from_bytes([7; 32]);
        let header = cipher.header.clone();
        let refused = |family: &FamilyKey, header| {
            assert_eq!(
                PieceCipher::new(family, header).open(0, &pieces[0]),
                Err(Error::Damaged)
            );
        };
        refused(&FamilyKey::from_bytes([8; 32]), header.clone());
        refused(&family, Header::new(header.len).unwrap());
        refused(
            &family,
            Header {
                len: header.len + 1,
                pieces: 2,
                ..header
            },
        );
    }

    #[test]
    fn wrong_sizes_are_refused() {
        assert_eq!(Header::new(0), Err(Error::Size));
        assert_eq!(Header::new(u64::MAX), Err(Error::Size));
        let (_, cipher, _) = sealed(PIECE_LEN + 5);
        assert_eq!(cipher.seal(1, &[0; 4]), Err(Error::Size));
        assert_eq!(cipher.seal(2, &[0; 5]), Err(Error::Size));
    }
}
