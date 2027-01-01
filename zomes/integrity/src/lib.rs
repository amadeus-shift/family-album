//! What the network itself refuses. One DNA serves both kinds of network:
//!
//! - The family network names its founder in the DNA properties. Whoever writes there has to show
//!   a confirmation, and every confirmation leads back to the founder. Others may only ask.
//! - An album network has no founder. Its seed travels encrypted, so only the family knows it.
//!
//! Contents are encrypted and cannot be judged here. Who is an admin *today* or was removed
//! depends on what a device has seen so far; every device works that out for itself (`core`).
use hdi::prelude::*;

/// One megabyte of an original plus what encryption adds.
pub const MAX_PIECE: usize = 1_000_100;
/// A photo with its preview and the list of pieces of a very long video.
pub const MAX_FACT: usize = 1_000_000;
pub const MAX_REQUEST: usize = 10_000;

#[derive(Serialize, Deserialize, Debug, Clone, SerializedBytes)]
pub struct Properties {
    pub founder: Option<AgentPubKey>,
}

/// Encrypted piece of an original.
#[hdk_entry_helper]
pub struct Piece {
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
    pub proof: Option<ActionHash>,
}

/// Anything the family says, encrypted.
#[hdk_entry_helper]
pub struct Fact {
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
    /// The confirmation of the author. The founder and album networks need none.
    pub proof: Option<ActionHash>,
}

/// Somebody with an invitation asks to be let in. Encrypted for those who know the invitation.
#[hdk_entry_helper]
pub struct Request {
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
}

/// Lets a device in and hands it the family keys, wrapped for this device alone.
#[hdk_entry_helper]
pub struct Confirmation {
    pub member: AgentPubKey,
    pub admin: bool,
    /// Another device of the author; for that nobody has to be an admin.
    pub own: bool,
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
    pub proof: Option<ActionHash>,
}

#[hdk_entry_types]
#[unit_enum(UnitEntryTypes)]
pub enum EntryTypes {
    #[entry_type(required_validations = 1)]
    Piece(Piece),
    Fact(Fact),
    Request(Request),
    Confirmation(Confirmation),
}

#[hdk_link_types]
pub enum LinkTypes {
    /// From [`everything`] to every fact, request and confirmation.
    All,
}

/// Where a device finds everything there is.
pub fn everything() -> ExternResult<EntryHash> {
    hash_entry(Entry::App(AppEntryBytes(
        SerializedBytes::try_from(Request { data: b"family-album/all".to_vec() }).map_err(|e| wasm_error!(e))?,
    )))
}

fn founder() -> ExternResult<Option<AgentPubKey>> {
    let properties = dna_info()?.modifiers.properties;
    Ok(Properties::try_from(properties).map_err(|e| wasm_error!(e))?.founder)
}

fn is(ok: bool, why: &str) -> ExternResult<ValidateCallbackResult> {
    Ok(if ok { ValidateCallbackResult::Valid } else { ValidateCallbackResult::Invalid(why.into()) })
}

/// The rights a proof gives its holder: `None` for a stranger, else whether they are an admin.
fn rights(author: &AgentPubKey, proof: &Option<ActionHash>) -> ExternResult<Option<bool>> {
    match founder()? {
        None => return Ok(Some(true)),
        Some(founder) if founder == *author => return Ok(Some(true)),
        Some(_) => {}
    }
    let Some(proof) = proof else { return Ok(None) };
    let record = must_get_valid_record(proof.clone())?;
    // Only the type check makes sure that this really is a confirmation and not a lookalike.
    let Some(EntryType::App(def)) = record.action().entry_type() else { return Ok(None) };
    if EntryTypes::deserialize_from_type(
        def.zome_index,
        def.entry_index,
        record.entry().as_option().ok_or(wasm_error!("proof without entry"))?,
    )?
    .is_none_or(|e| !matches!(e, EntryTypes::Confirmation(_)))
    {
        return Ok(None);
    }
    let confirmation: Option<Confirmation> = record.entry().to_app_option().map_err(|e| wasm_error!(e))?;
    Ok(confirmation.filter(|c| c.member == *author).map(|c| c.admin))
}

fn entry(entry: EntryTypes, author: &AgentPubKey) -> ExternResult<ValidateCallbackResult> {
    match entry {
        EntryTypes::Piece(p) => {
            is(p.data.len() <= MAX_PIECE && rights(author, &p.proof)?.is_some(), "piece: too large or not a member")
        }
        EntryTypes::Fact(f) => {
            is(f.data.len() <= MAX_FACT && rights(author, &f.proof)?.is_some(), "fact: too large or not a member")
        }
        EntryTypes::Request(r) => is(r.data.len() <= MAX_REQUEST, "request: too large"),
        EntryTypes::Confirmation(c) => {
            let allowed = match rights(author, &c.proof)? {
                Some(true) => true,
                Some(false) => c.own && !c.admin,
                None => false,
            };
            is(allowed && c.data.len() <= MAX_FACT, "confirmation: not allowed")
        }
    }
}

#[hdk_extern]
pub fn validate(op: Op) -> ExternResult<ValidateCallbackResult> {
    match op.flattened::<EntryTypes, LinkTypes>()? {
        FlatOp::CreateEntry(OpEntry::CreateEntry { app_entry, action })
        | FlatOp::CreateRecord(OpRecord::CreateEntry { app_entry, action }) => entry(app_entry, action.author()),
        FlatOp::CreateRecord(OpRecord::CreateLink { action, .. }) => link(&action),
        FlatOp::Link(OpLink::CreateLink { action, .. }) => link(&action),
        // Nothing is ever changed or taken back; a later fact says what is different.
        FlatOp::CreateEntry(OpEntry::UpdateEntry { .. })
        | FlatOp::CreateRecord(OpRecord::UpdateEntry { .. } | OpRecord::DeleteEntry { .. } | OpRecord::DeleteLink { .. })
        | FlatOp::Update(_)
        | FlatOp::Delete(_)
        | FlatOp::Link(_) => is(false, "nothing is changed or deleted"),
        _ => is(true, ""),
    }
}

/// Everybody lists their own things only. The target was checked itself, so strangers cannot
/// fill the list with more than requests.
fn link(action: &TypedAction<CreateLinkData>) -> ExternResult<ValidateCallbackResult> {
    let Some(target) = action.target_address.clone().into_action_hash() else { return is(false, "link: not to an action") };
    if action.base_address != everything()?.into() || !action.tag.0.is_empty() {
        return is(false, "link: wrong place");
    }
    is(must_get_action(target)?.action().author() == action.author(), "link: to somebody else's")
}
