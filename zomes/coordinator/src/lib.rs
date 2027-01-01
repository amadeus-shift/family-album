//! Thin: writes what the node hands over and reads only what this device already has.
use album_integrity::*;
use hdk::prelude::*;
use serde_bytes::ByteBuf;

/// One thing said in a network.
#[derive(Serialize, Deserialize, Debug, SerializedBytes)]
pub struct Item {
    pub hash: ActionHash,
    pub author: AgentPubKey,
    /// Microseconds since 1970, by the clock of the author.
    pub time: i64,
    pub content: Content,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum Content {
    Fact(ByteBuf),
    Request(ByteBuf),
    Confirmation(Confirmation),
}

fn say(entry: EntryTypes) -> ExternResult<ActionHash> {
    let hash = create_entry(entry)?;
    create_link(everything()?, hash.clone(), LinkTypes::All, ())?;
    Ok(hash)
}

#[hdk_extern]
pub fn add_piece(piece: Piece) -> ExternResult<ActionHash> {
    create_entry(EntryTypes::Piece(piece))
}

#[hdk_extern]
pub fn add_fact(fact: Fact) -> ExternResult<ActionHash> {
    say(EntryTypes::Fact(fact))
}

#[hdk_extern]
pub fn add_request(request: Request) -> ExternResult<ActionHash> {
    say(EntryTypes::Request(request))
}

#[hdk_extern]
pub fn add_confirmation(confirmation: Confirmation) -> ExternResult<ActionHash> {
    say(EntryTypes::Confirmation(confirmation))
}

/// Everything known on this device, without asking anybody.
#[hdk_extern]
pub fn list(_: ()) -> ExternResult<Vec<ActionHash>> {
    let query = LinkQuery::try_new(everything()?, LinkTypes::All)?;
    Ok(get_links(query, GetStrategy::Local)?.into_iter().filter_map(|l| l.target.into_action_hash()).collect())
}

/// Reads several at once; what has not arrived yet is left out.
#[hdk_extern]
pub fn read(hashes: Vec<ActionHash>) -> ExternResult<Vec<Item>> {
    let mut items = Vec::with_capacity(hashes.len());
    for hash in hashes {
        let Some(record) = get(hash.clone(), GetOptions::local())? else { continue };
        let Some(EntryType::App(def)) = record.action().entry_type() else { continue };
        let Some(entry) = record.entry().as_option() else { continue };
        let content = match EntryTypes::deserialize_from_type(def.zome_index, def.entry_index, entry)? {
            Some(EntryTypes::Fact(f)) => Content::Fact(ByteBuf::from(f.data)),
            Some(EntryTypes::Request(r)) => Content::Request(ByteBuf::from(r.data)),
            Some(EntryTypes::Confirmation(c)) => Content::Confirmation(c),
            _ => continue,
        };
        items.push(Item { hash, author: record.action().author().clone(), time: record.action().timestamp().as_micros(), content });
    }
    Ok(items)
}

#[hdk_extern]
pub fn piece(hash: ActionHash) -> ExternResult<Option<ByteBuf>> {
    let Some(record) = get(hash, GetOptions::local())? else { return Ok(None) };
    let piece: Option<Piece> = record.entry().to_app_option().map_err(|e| wasm_error!(e))?;
    Ok(piece.map(|p| ByteBuf::from(p.data)))
}
