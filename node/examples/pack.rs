//! Puts the zomes into the one .happ file: `cargo run --example pack`.
use holochain_types::prelude::{AppManifest, ValidatedDnaManifest};
use mr_bundle::FileSystemBundler;

#[tokio::main]
async fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../happ");
    FileSystemBundler::bundle_to::<ValidatedDnaManifest>(dir.join("dna.yaml"), dir.join("family_album.dna")).await.expect("dna");
    FileSystemBundler::bundle_to::<AppManifest>(dir.join("happ.yaml"), dir.join("family_album.happ")).await.expect("happ");
}
