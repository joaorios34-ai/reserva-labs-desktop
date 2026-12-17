fn main() {
    // "notificar" é o comando do programa; a permissão allow-notificar é dada só ao site
    // (capabilities/site.json).
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["notificar"])),
    )
    .expect("erro no build do Tauri");
}
