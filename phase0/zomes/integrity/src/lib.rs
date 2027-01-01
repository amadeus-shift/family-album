use hdi::prelude::*;

/// Encrypted piece of an original (~1 MB).
#[hdk_entry_helper]
pub struct Chunk {
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
}

/// Directory entry of one photo or video.
#[hdk_entry_helper]
pub struct Photo {
    pub sha256: [u8; 32],
    pub size: u64,
    pub chunks: Vec<ActionHash>,
    #[serde(with = "serde_bytes")]
    pub preview: Vec<u8>,
}

#[hdk_entry_types]
#[unit_enum(UnitEntryTypes)]
pub enum EntryTypes {
    Chunk(Chunk),
    Photo(Photo),
}

#[hdk_link_types]
pub enum LinkTypes {
    AllPhotos,
}

#[hdk_extern]
pub fn validate(_op: Op) -> ExternResult<ValidateCallbackResult> {
    Ok(ValidateCallbackResult::Valid)
}
