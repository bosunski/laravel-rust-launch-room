use std::collections::BTreeMap;
use std::path::PathBuf;

use vite::Vite;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let public = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../public");
    let vite = Vite::with_public_dir(&public)
        .hot_file(public.join("build/.worker-hot"))
        .watch(false);
    let manifest = vite.manifest_path();
    println!("cargo::rerun-if-changed=../public/build/manifest.json");
    println!("cargo::rerun-if-changed=../resources/views");
    println!("cargo::rerun-if-changed=../database/migrations/d1");
    println!("cargo::rerun-if-changed=../database/migrations/incident-timeline");
    let entries: BTreeMap<String, serde_json::Value> = serde_json::from_slice(
        &std::fs::read(&manifest).map_err(|error| format!("run `npm run build` in the starter first: {error}"))?,
    )?;

    let app = "resources/js/app.tsx";
    if !entries.contains_key(app) {
        return Err(format!("missing {app} in the Vite manifest").into());
    }
    let tags: BTreeMap<_, _> = entries
        .keys()
        .filter(|entry| entry.starts_with("resources/js/pages/"))
        .map(|entry| (entry, vite.tags([app, entry])))
        .collect();
    let version = vite.manifest_hash().ok_or("the Vite manifest could not be loaded")?;
    println!("cargo::rustc-env=VITE_ASSET_VERSION={version}");
    let output = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?);
    std::fs::write(output.join("vite-tags.json"), serde_json::to_vec(&tags)?)?;
    Ok(())
}
