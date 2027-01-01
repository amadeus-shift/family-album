//! What the devices of one person tell each other, so that each has all families and groups of
//! that person. It travels in every family they share, sealed for these devices alone.
use crate::family::{decode, encode, Asking};
use crate::keys::{DevicePublic, DeviceSecret, InviteSecret};
use crate::ticket::Ticket;
use crate::original::Error;
use crate::Agent;
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    /// Tells in every family which device this is.
    pub id: [u8; 16],
    /// Families that are or were on this device. None of them comes again by itself.
    pub had: BTreeSet<[u8; 32]>,
    pub offers: Vec<Offer>,
    pub seen: Seen,
}

/// What the person has looked at in this family, on whichever device.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seen {
    /// Up to when things had arrived where they were looked at, by album and person. One moment for
    /// all would not do: what is still on its way to one device may long be on the other.
    pub until: BTreeMap<u64, i64>,
    pub texts: BTreeSet<u64>,
    pub visited: bool,
}

impl Seen {
    pub fn look(&mut self, mark: u64, time: i64) {
        let until = self.until.entry(mark).or_insert(time);
        *until = time.max(*until);
    }

    pub fn has(&self, mark: u64, time: i64) -> bool {
        self.until.get(&mark).is_some_and(|until| time <= *until)
    }

    pub fn join(&mut self, other: &Self) {
        other.until.iter().for_each(|(mark, time)| self.look(*mark, *time));
        self.texts.extend(&other.texts);
        self.visited |= other.visited;
    }
}

/// Lets one device into a family without asking again: it was confirmed once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub to: [u8; 16],
    pub code: String,
    /// Everybody in a family can read its invitations. This, only the own devices know.
    pub token: InviteSecret,
}

#[derive(Serialize, Deserialize)]
struct Padded {
    own: Own,
    pad: ByteBuf,
}

/// The length must not tell in how many families somebody is.
const STEP: usize = 2048;

impl Own {
    pub fn seal<'a>(&self, to: impl Iterator<Item = (&'a Agent, &'a DevicePublic)>) -> Result<Vec<(Agent, ByteBuf)>, Error> {
        let pad = ByteBuf::from(vec![0; STEP - encode(self).len() % STEP]);
        let plain = zeroize::Zeroizing::new(encode(&Padded { own: self.clone(), pad }));
        to.map(|(agent, public)| Ok((*agent, ByteBuf::from(public.wrap(&plain)?)))).collect()
    }

    pub fn open(sealed: &[(Agent, ByteBuf)], me: &Agent, secret: &DeviceSecret) -> Option<Self> {
        let (_, mine) = sealed.iter().find(|(to, _)| to == me)?;
        let plain = zeroize::Zeroizing::new(secret.unwrap(mine).ok()?);
        decode::<Padded>(&plain).ok().map(|p| p.own)
    }
}

impl Offer {
    pub fn ticket(&self) -> Option<Ticket> {
        Ticket::read(&self.code).filter(|t| t.own)
    }

    /// Whether this request comes from the device the offer was made to.
    pub fn fits(&self, asking: &Asking) -> bool {
        asking.own && asking.quiet && self.ticket().is_some_and(|t| t.invite == asking.invite) && self.token.open(&asking.device, &asking.proof).is_ok()
    }
}

/// Shows that `device` knows the token, without saying it.
pub fn proof(token: &InviteSecret, device: &Agent) -> Result<ByteBuf, Error> {
    token.seal(device, &[]).map(ByteBuf::from)
}
