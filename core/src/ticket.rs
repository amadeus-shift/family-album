//! What the QR code says. It lets a device into the family network and ask there, no more.

use crate::keys::InviteSecret;
use crate::Agent;

const PREFIX: &str = "LEPORELLO:";
const VERSION: u8 = 1;
const SIGNS: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    /// Seed and founder together decide which network it is.
    pub network: [u8; 32],
    pub founder: Agent,
    pub invite: [u8; 16],
    pub secret: InviteSecret,
    /// For another device of the same person.
    pub own: bool,
    pub pictures: u32,
    pub bytes: u64,
    pub family: String,
    pub invited_by: String,
}

impl Ticket {
    pub fn code(&self) -> String {
        let mut out = vec![VERSION, self.own as u8];
        out.extend(self.network);
        out.extend(self.founder);
        out.extend(self.invite);
        out.extend(self.secret.0);
        out.extend(self.pictures.to_be_bytes());
        out.extend(self.bytes.to_be_bytes());
        for text in [&self.family, &self.invited_by] {
            let short = shorten(text);
            out.push(short.len() as u8);
            out.extend(short.as_bytes());
        }
        PREFIX.to_owned() + &base45(&out)
    }

    pub fn read(code: &str) -> Option<Self> {
        let bytes = unbase45(code.trim().strip_prefix(PREFIX)?)?;
        let rest = &mut bytes.as_slice();
        let [version, own] = take(rest)?;
        if version != VERSION || own > 1 {
            return None;
        }
        let ticket = Self {
            own: own == 1,
            network: take(rest)?,
            founder: take(rest)?,
            invite: take(rest)?,
            secret: InviteSecret(take(rest)?),
            pictures: u32::from_be_bytes(take(rest)?),
            bytes: u64::from_be_bytes(take(rest)?),
            family: text(rest)?,
            invited_by: text(rest)?,
        };
        rest.is_empty().then_some(ticket)
    }
}

fn shorten(text: &str) -> &str {
    let mut end = text.len().min(40);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn take<const N: usize>(rest: &mut &[u8]) -> Option<[u8; N]> {
    let (head, tail) = rest.split_first_chunk()?;
    *rest = tail;
    Some(*head)
}

fn text(rest: &mut &[u8]) -> Option<String> {
    let [len] = take(rest)?;
    let (head, tail) = rest.split_at_checked(len.into())?;
    *rest = tail;
    String::from_utf8(head.to_vec()).ok()
}

/// RFC 9285. QR codes store these signs a quarter tighter than Base64, so the dots stay larger.
fn base45(bytes: &[u8]) -> String {
    let mut out = String::new();
    for pair in bytes.chunks(2) {
        let mut rest = pair.iter().fold(0, |sum, b| sum * 256 + usize::from(*b));
        for _ in 0..=pair.len() {
            out.push(SIGNS[rest % 45].into());
            rest /= 45;
        }
    }
    out
}

fn unbase45(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for signs in text.as_bytes().chunks(3) {
        let mut sum = 0;
        for sign in signs.iter().rev() {
            sum = sum * 45 + SIGNS.iter().position(|s| s == sign)? as u32;
        }
        match signs.len() {
            3 => out.extend(u16::try_from(sum).ok()?.to_be_bytes()),
            2 => out.push(u8::try_from(sum).ok()?),
            _ => return None,
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_of_the_standard() {
        for (plain, coded) in [
            ("AB", "BB8"),
            ("Hello!!", "%69 VD92EX0"),
            ("base-45", "UJCLQE7W581"),
        ] {
            assert_eq!(base45(plain.as_bytes()), coded);
            assert_eq!(unbase45(coded).unwrap(), plain.as_bytes());
        }
        assert_eq!(unbase45("GGW"), None);
        assert_eq!(unbase45("a"), None);
    }

    #[test]
    fn ticket_survives_the_code_and_nonsense_is_refused() {
        let ticket = Ticket {
            network: [1; 32],
            founder: [2; 32],
            invite: [3; 16],
            secret: InviteSecret([4; 32]),
            own: false,
            pictures: 2140,
            bytes: 8_400_000_000,
            family: "Müller-Übersax".into(),
            invited_by: "Grossmüetti 👵".into(),
        };
        let code = ticket.code();
        assert_eq!(Ticket::read(&code), Some(ticket));
        assert_eq!(Ticket::read(&code[..code.len() - 3]), None);
        assert_eq!(Ticket::read(&(code + "000")), None);
        assert_eq!(Ticket::read("https://example.org"), None);
        assert_eq!(Ticket::read("LEPORELLO:"), None);
    }
}
