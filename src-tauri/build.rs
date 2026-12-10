fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&["run_fixture"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to build Latchwell application manifest");
}
