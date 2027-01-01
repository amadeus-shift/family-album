use album_integrity::*;
use hdk::prelude::*;

fn anchor() -> ExternResult<EntryHash> {
    Path::from("photos").path_entry_hash()
}

#[hdk_extern]
pub fn add_chunk(data: serde_bytes::ByteBuf) -> ExternResult<ActionHash> {
    create_entry(EntryTypes::Chunk(Chunk { data: data.into_vec() }))
}

#[hdk_extern]
pub fn add_photo(photo: Photo) -> ExternResult<ActionHash> {
    let hash = create_entry(EntryTypes::Photo(photo))?;
    create_link(anchor()?, hash.clone(), LinkTypes::AllPhotos, ())?;
    Ok(hash)
}

/// Only what is already on this device.
#[hdk_extern]
pub fn list_local(_: ()) -> ExternResult<Vec<ActionHash>> {
    let query = LinkQuery::try_new(anchor()?, LinkTypes::AllPhotos)?;
    Ok(get_links(query, GetStrategy::Local)?
        .into_iter()
        .filter_map(|l| l.target.into_action_hash())
        .collect())
}

#[hdk_extern]
pub fn photo_local(hash: ActionHash) -> ExternResult<Option<Photo>> {
    let Some(record) = get(hash, GetOptions::local())? else { return Ok(None) };
    record.entry().to_app_option().map_err(|e| wasm_error!(e))
}

#[hdk_extern]
pub fn chunk_local(hash: ActionHash) -> ExternResult<Option<serde_bytes::ByteBuf>> {
    let Some(record) = get(hash, GetOptions::local())? else { return Ok(None) };
    let chunk: Option<Chunk> = record.entry().to_app_option().map_err(|e| wasm_error!(e))?;
    Ok(chunk.map(|c| serde_bytes::ByteBuf::from(c.data)))
}

/// Removes one album network from this device only.
#[hdk_extern]
pub fn drop_network(id: CloneCellId) -> ExternResult<()> {
    disable_clone_cell(DisableCloneCellInput { clone_cell_id: id.clone() })?;
    delete_clone_cell(DeleteCloneCellInput { clone_cell_id: id })
}
