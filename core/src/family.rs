//! Works out who belongs to the family, who may do what and which albums there are.
//!
//! Every device gets the same facts sooner or later, in any order, and comes to the same result
//! because it replays them by time. A fact its author was not entitled to simply does not count.

use crate::keys::{DevicePublic, InviteSecret, KeyId, KeyRing};
use crate::original::Error;
use crate::{Agent, AlbumId, Hash, PersonId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const DAY: i64 = 86_400_000_000;
/// Two who remove each other within this time did not know of the other's removal.
const AT_ONCE: i64 = 600_000_000;
const ABSENT: i64 = 21 * DAY;
const NOTICE: i64 = 7 * DAY;
pub const BIN: i64 = 30 * DAY;

/// Written in the family network. Unknown ones of later versions are skipped when reading.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fact {
    /// The first fact of a family, by its founder.
    Founded { family: String, name: String, keys: DevicePublic },
    Name { name: String },
    Invite { id: [u8; 16], own: bool },
    Decline { request: Hash },
    /// With the new family key for everyone who stays. One's own person means leaving.
    Remove { person: PersonId, keys: Rekey },
    RemoveDevice { device: Agent, keys: Rekey },
    /// Hands on keys that a device should have but did not get.
    Rekey(Rekey),
    Admin { person: PersonId, on: bool },
    /// The founder's role goes to another admin.
    Head { person: PersonId },
    Takeover,
    TakeoverStop,
    /// The family itself gets another name.
    Rename { family: String },
    /// The head ends the family for everybody, or thinks better of it.
    Dissolve { on: bool },
    /// The app was opened by hand. At most once a day.
    Opened,
    Album { id: AlbumId, network: [u8; 32], title: String, year: Option<i32> },
    Title { album: AlbumId, title: String },
    DeleteAlbum { album: AlbumId },
    RestoreAlbum { album: AlbumId },
    /// The key this device signs with in an album network.
    Seat { album: AlbumId, agent: Agent },
    /// This device has so many pictures of the album completely.
    Has { album: AlbumId, pictures: u32 },
    /// "I would like to take the album off this phone, does somebody keep it?"
    MayDrop { album: AlbumId },
    /// "I keep it", only to be given while the device has it completely.
    Keep { album: AlbumId, to: Agent },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rekey {
    pub key: KeyId,
    /// The key wrapped for each device.
    pub wrapped: Vec<(Agent, serde_bytes::ByteBuf)>,
}

/// What somebody with an invitation says about themselves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub name: String,
    pub keys: DevicePublic,
}

/// Goes with a confirmation, readable by all: the keys inside are wrapped for the new device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Admission {
    pub request: Hash,
    pub keys: Vec<KeyId>,
    #[serde(with = "serde_bytes")]
    pub wrapped: Vec<u8>,
}

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    rmp_serde::to_vec_named(value).expect("plain data can always be written")
}

pub fn decode<T: for<'a> Deserialize<'a>>(bytes: &[u8]) -> Result<T, Error> {
    rmp_serde::from_slice(bytes).map_err(|_| Error::Damaged)
}

pub fn seal_request(invite: &[u8; 16], secret: &InviteSecret, author: &Agent, request: &Request) -> Result<Vec<u8>, Error> {
    let mut out = invite.to_vec();
    out.extend(secret.seal(author, &encode(request))?);
    Ok(out)
}

pub fn open_request(ring: &KeyRing, author: &Agent, sealed: &[u8]) -> Result<([u8; 16], Request), Error> {
    let (invite, rest) = sealed.split_first_chunk::<16>().ok_or(Error::Damaged)?;
    ring.keys()
        .iter()
        .find_map(|key| key.invitation(invite).open(author, rest).ok())
        .ok_or(Error::Damaged)
        .and_then(|plain| Ok((*invite, decode(&plain)?)))
}

#[derive(Clone, Debug)]
pub struct Item {
    pub hash: Hash,
    pub author: Agent,
    /// Microseconds since 1970, by the author's clock.
    pub time: i64,
    pub said: Said,
}

#[derive(Clone, Debug)]
pub enum Said {
    Fact(Fact),
    Request { invite: [u8; 16], request: Request },
    Confirmation { member: Agent, own: bool, admission: Admission },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Head,
    Admin,
    Member,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
    pub invited_by: Option<PersonId>,
    pub role: Role,
    pub since: i64,
    /// When the person opened the app last.
    pub opened: i64,
    pub removed: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub person: PersonId,
    pub keys: DevicePublic,
    pub since: i64,
    pub removed: Option<i64>,
    has_keys: BTreeSet<KeyId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asking {
    pub request: Hash,
    pub device: Agent,
    pub name: String,
    pub keys: DevicePublic,
    pub invited_by: PersonId,
    /// A further device of the inviting person, nobody has to be asked.
    pub own: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Album {
    pub id: AlbumId,
    pub network: [u8; 32],
    pub title: String,
    pub year: Option<i32>,
    pub by: PersonId,
    pub since: i64,
    pub deleted: Option<i64>,
    /// How many pictures each device has completely.
    pub has: BTreeMap<Agent, u32>,
    /// Who asked to take it off their device, and who promised to keep it for them.
    pub drops: BTreeMap<Agent, (i64, BTreeSet<Agent>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Takeover {
    pub by: PersonId,
    pub effective: i64,
}

/// For the cards above the timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Joined(PersonId),
    NewDevice(PersonId),
    Removed { person: PersonId, by: PersonId },
}

#[derive(Clone, Debug, Default)]
pub struct Family {
    pub name: String,
    pub people: BTreeMap<PersonId, Person>,
    pub devices: BTreeMap<Agent, Device>,
    pub asking: Vec<Asking>,
    pub albums: BTreeMap<AlbumId, Album>,
    /// Key in an album network → device.
    pub seats: BTreeMap<Agent, Agent>,
    /// What new things are sealed with.
    pub key: KeyId,
    pub takeover: Option<Takeover>,
    /// Since when the family is about to end.
    pub dissolved: Option<i64>,
    pub news: Vec<(i64, News)>,
    invites: BTreeMap<[u8; 16], (PersonId, bool)>,
    used: BTreeSet<[u8; 16]>,
    requests: BTreeMap<Hash, (Agent, [u8; 16], Request)>,
    declined: BTreeSet<Hash>,
    removals: BTreeMap<PersonId, (PersonId, i64)>,
    keys: BTreeSet<KeyId>,
}

impl Family {
    /// `first` is the key the family was founded with, known from the founding device onwards.
    pub fn replay(founder: Agent, first: KeyId, mut items: Vec<Item>, now: i64) -> Self {
        items.sort_by_key(|i| (i.time, i.hash));
        let mut family = Self { key: first, keys: [first].into(), ..Self::default() };
        // Requests stand on their own: whoever judges them may have a clock that runs behind.
        for item in &items {
            if let Said::Request { invite, request } = &item.said {
                family.requests.insert(item.hash, (item.author, *invite, request.clone()));
            }
        }
        // What somebody says before their confirmation, by a slower clock, waits for it.
        let mut waiting: BTreeMap<Agent, Vec<&Item>> = BTreeMap::new();
        for item in &items {
            family.pass_to(item.time);
            let mut next = vec![item];
            while let Some(item) = next.pop() {
                let known = family.devices.contains_key(&item.author) || (item.author == founder && matches!(item.said, Said::Fact(Fact::Founded { .. })));
                if known {
                    if let Some(admitted) = family.take(item, founder) {
                        next.extend(waiting.remove(&admitted).unwrap_or_default().into_iter().rev());
                    }
                } else if !matches!(item.said, Said::Request { .. }) {
                    waiting.entry(item.author).or_default().push(item);
                }
            }
        }
        family.pass_to(now);
        family.albums.retain(|_, a| a.deleted.is_none_or(|t| now < t + BIN));
        family.asking = family.still_asking();
        family
    }

    fn still_asking(&self) -> Vec<Asking> {
        self.requests
            .iter()
            .filter(|(hash, (device, invite, _))| {
                !self.declined.contains(*hash) && !self.used.contains(invite) && !self.devices.contains_key(device)
            })
            .filter_map(|(hash, (device, invite, request))| {
                let (invited_by, own) = *self.invites.get(invite)?;
                self.active(&invited_by).then(|| Asking {
                    request: *hash,
                    device: *device,
                    name: request.name.clone(),
                    keys: request.keys.clone(),
                    invited_by,
                    own,
                })
            })
            .collect()
    }

    pub fn active(&self, person: &PersonId) -> bool {
        self.people.get(person).is_some_and(|p| p.removed.is_none())
    }

    pub fn admin(&self, person: &PersonId) -> bool {
        self.people.get(person).is_some_and(|p| p.removed.is_none() && p.role != Role::Member)
    }

    pub fn head(&self) -> Option<PersonId> {
        self.people.values().find(|p| p.role == Role::Head).map(|p| p.id)
    }

    /// Whether the person went of their own accord.
    pub fn left(&self, person: &PersonId) -> bool {
        self.removals.get(person).is_some_and(|(by, _)| by == person)
    }

    /// Who spoke with this key in an album network at that time.
    pub fn speaker(&self, seat: &Agent, time: i64) -> Option<PersonId> {
        let device = self.devices.get(self.seats.get(seat)?)?;
        let person = self.people.get(&device.person)?;
        let gone = [device.removed, person.removed].into_iter().flatten().min();
        gone.is_none_or(|gone| time < gone).then_some(person.id)
    }

    pub fn devices_now(&self) -> impl Iterator<Item = (&Agent, &Device)> {
        self.devices.iter().filter(|(_, d)| d.removed.is_none() && self.active(&d.person))
    }

    /// Devices that lack a family key, because two things happened at once.
    pub fn lacking(&self) -> Vec<(Agent, KeyId)> {
        self.devices_now().flat_map(|(a, d)| self.keys.difference(&d.has_keys).map(|k| (*a, *k))).collect()
    }

    /// Whether an admin may ask to take over now.
    pub fn may_take_over(&self, person: &PersonId, now: i64) -> bool {
        let absent = self.head().and_then(|h| self.people.get(&h)).is_some_and(|h| h.opened + ABSENT <= now);
        absent && self.takeover.is_none() && self.admin(person) && self.head() != Some(*person)
    }

    fn pass_to(&mut self, time: i64) {
        if let Some(t) = self.takeover.take_if(|t| t.effective <= time) {
            self.crown(t.by, Role::Member);
        }
    }

    fn crown(&mut self, person: PersonId, before: Role) {
        if !self.admin(&person) {
            return;
        }
        for p in self.people.values_mut() {
            if p.role == Role::Head {
                p.role = before;
            }
            if p.id == person {
                p.role = Role::Head;
            }
        }
    }

    fn admit(&mut self, agent: Agent, person: PersonId, keys: &DevicePublic, has: &[KeyId], since: i64) {
        self.devices.insert(
            agent,
            Device { person, keys: keys.clone(), since, removed: None, has_keys: has.iter().copied().collect() },
        );
    }

    fn rekey(&mut self, rekey: &Rekey, current: bool) {
        // A key nobody new gets would lock the family out; only a fresh one becomes current.
        if self.keys.insert(rekey.key) && current {
            self.key = rekey.key;
        }
        for (agent, _) in &rekey.wrapped {
            if let Some(device) = self.devices.get_mut(agent) {
                device.has_keys.insert(rekey.key);
            }
        }
    }

    /// Applies one item. Returns the device it let in, if any.
    fn take(&mut self, item: &Item, founder: Agent) -> Option<Agent> {
        let time = item.time;
        if let Said::Fact(Fact::Founded { family, name, keys }) = &item.said {
            if item.author == founder && self.people.is_empty() {
                self.name = family.clone();
                self.people.insert(
                    founder,
                    Person { id: founder, name: name.clone(), invited_by: None, role: Role::Head, since: time, opened: time, removed: None },
                );
                let first = self.key;
                self.admit(founder, founder, keys, &[first], time);
                return Some(founder);
            }
            return None;
        }
        let device = self.devices.get(&item.author)?;
        let me = device.person;
        if device.removed.is_some() {
            return None;
        }
        if !self.active(&me) {
            // Both removed each other without knowing: then both are out.
            if let Said::Fact(Fact::Remove { person, .. }) = &item.said {
                let at_once = self.removals.get(&me).is_some_and(|(by, t)| by == person && (time - t).abs() <= AT_ONCE);
                if at_once && !self.admin(person) {
                    self.remove(*person, me, time);
                }
            }
            return None;
        }
        match &item.said {
            Said::Request { .. } => {}
            Said::Confirmation { member, own, admission } => return self.confirm(me, *member, *own, admission, time),
            Said::Fact(fact) => self.apply(fact, item.author, me, time),
        }
        None
    }

    fn confirm(&mut self, me: PersonId, member: Agent, own: bool, admission: &Admission, time: i64) -> Option<Agent> {
        let (device, invite, request) = self.requests.get(&admission.request)?.clone();
        let (invited_by, for_own) = *self.invites.get(&invite)?;
        let allowed = if own { for_own && invited_by == me } else { !for_own && self.admin(&me) };
        if !allowed || device != member || self.devices.contains_key(&member) || !self.used.insert(invite) {
            return None;
        }
        if own {
            self.news.push((time, News::NewDevice(me)));
        } else {
            self.people.insert(
                member,
                Person { id: member, name: request.name, invited_by: Some(invited_by), role: Role::Member, since: time, opened: time, removed: None },
            );
            self.news.push((time, News::Joined(member)));
        }
        self.admit(member, if own { me } else { member }, &request.keys, &admission.keys, time);
        Some(member)
    }

    fn remove(&mut self, person: PersonId, by: PersonId, time: i64) {
        if let Some(p) = self.people.get_mut(&person) {
            p.removed = Some(time);
            p.role = Role::Member;
            self.removals.insert(person, (by, time));
            self.news.push((time, News::Removed { person, by }));
            self.takeover.take_if(|t| t.by == person);
        }
    }

    fn apply(&mut self, fact: &Fact, device: Agent, me: PersonId, time: i64) {
        let admin = self.admin(&me);
        let head = self.head() == Some(me);
        match fact {
            Fact::Founded { .. } => {}
            Fact::Name { name } => self.people.get_mut(&me).expect("active").name = name.clone(),
            Fact::Invite { id, own } => {
                self.invites.entry(*id).or_insert((me, *own));
            }
            Fact::Decline { request } => {
                if admin {
                    self.declined.insert(*request);
                }
            }
            Fact::Remove { person, keys } => {
                // Admins cannot be removed; everybody but the head may leave.
                if self.active(person) && if *person == me { !head } else { !self.admin(person) } {
                    self.remove(*person, me, time);
                    self.rekey(keys, true);
                }
            }
            Fact::RemoveDevice { device: gone, keys } => {
                let others = self.devices.iter().any(|(a, d)| a != gone && d.person == me && d.removed.is_none());
                if let Some(d) = self.devices.get_mut(gone).filter(|d| d.person == me && d.removed.is_none() && others) {
                    d.removed = Some(time);
                    self.rekey(keys, true);
                }
            }
            Fact::Rekey(keys) => {
                if self.keys.contains(&keys.key) {
                    self.rekey(keys, false);
                }
            }
            Fact::Admin { person, on } => {
                if let Some(p) = self.people.get_mut(person).filter(|p| head && *person != me && p.removed.is_none()) {
                    p.role = if *on { Role::Admin } else { Role::Member };
                    if !on {
                        self.takeover.take_if(|t| t.by == *person);
                    }
                }
            }
            Fact::Head { person } => {
                if head && *person != me {
                    self.crown(*person, Role::Admin);
                }
            }
            Fact::Takeover => {
                if self.may_take_over(&me, time) {
                    self.takeover = Some(Takeover { by: me, effective: time + NOTICE });
                }
            }
            // The head stays, or the admin thinks better of it.
            Fact::TakeoverStop => {
                self.takeover.take_if(|t| head || t.by == me);
            }
            Fact::Rename { family } => {
                if admin && !family.trim().is_empty() {
                    self.name = family.clone();
                }
            }
            Fact::Dissolve { on } => {
                if head {
                    self.dissolved = on.then_some(time);
                }
            }
            Fact::Opened => {
                let person = self.people.get_mut(&me).expect("active");
                person.opened = person.opened.max(time);
            }
            Fact::Album { id, network, title, year } => {
                self.albums.entry(*id).or_insert(Album {
                    id: *id,
                    network: *network,
                    title: title.clone(),
                    year: *year,
                    by: me,
                    since: time,
                    deleted: None,
                    has: BTreeMap::new(),
                    drops: BTreeMap::new(),
                });
            }
            Fact::Title { album, title } => self.album(album, |a| a.title = title.clone()),
            Fact::DeleteAlbum { album } if admin => self.album(album, |a| a.deleted = Some(time)),
            // After thirty days the first devices have already let go of it.
            Fact::RestoreAlbum { album } if admin => self.album(album, |a| {
                a.deleted.take_if(|t| time < *t + BIN);
            }),
            Fact::DeleteAlbum { .. } | Fact::RestoreAlbum { .. } => {}
            Fact::Seat { agent, .. } => {
                self.seats.entry(*agent).or_insert(device);
            }
            Fact::Has { album, pictures } => self.album(album, |a| {
                a.has.insert(device, *pictures);
                // It came back, or the person changed their mind.
                a.drops.remove(&device);
            }),
            Fact::MayDrop { album } => self.album(album, |a| {
                // Whoever wants to let go no longer counts as somebody who keeps it.
                a.has.remove(&device);
                a.drops.values_mut().for_each(|(_, keepers)| {
                    keepers.remove(&device);
                });
                a.drops.insert(device, (time, BTreeSet::new()));
            }),
            Fact::Keep { album, to } => self.album(album, |a| {
                // Who promised to keep it and later asks to drop it needs a promise of their own.
                if !a.drops.contains_key(&device) {
                    if let Some((_, keepers)) = a.drops.get_mut(to) {
                        keepers.insert(device);
                    }
                }
            }),
        }
    }

    fn album(&mut self, id: &AlbumId, change: impl FnOnce(&mut Album)) {
        if let Some(album) = self.albums.get_mut(id) {
            change(album);
        }
    }
}
