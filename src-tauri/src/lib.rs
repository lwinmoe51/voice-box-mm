use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{atomic::AtomicBool, Arc, Mutex},
};
use tauri::Manager;

mod commands;
pub mod tts;

pub struct BackendState {
    pub resources_dir: PathBuf,
    pub engines: Arc<Mutex<HashMap<String, tts::engine::Engine>>>,
    pub is_generating: Arc<AtomicBool>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Prefer the portable ZIP layout beside the executable. Fall back to
            // Tauri's managed resource directory for development and bundled installs.
            let executable_resources = std::env::current_exe()?
                .parent()
                .map(|directory| directory.join("resources"));
            let has_model_resources = |directory: &PathBuf| {
                directory.join("onnx/shoon/encoder.onnx").is_file()
                    && directory.join("espeak-ng/espeak-ng-data").is_dir()
            };
            let resources = executable_resources
                .filter(&has_model_resources)
                .or_else(|| {
                    let tauri_resource_dir = app.path().resource_dir().ok()?;
                    [
                        tauri_resource_dir.join("resources"),
                        tauri_resource_dir,
                        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources"),
                    ]
                    .into_iter()
                    .find(has_model_resources)
                })
                .ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        "could not locate portable or Tauri-managed resources",
                    )
                })?;
            crate::tts::engine::initialize_ort(&resources)?;
            app.manage(BackendState {
                resources_dir: resources,
                engines: Arc::new(Mutex::new(HashMap::new())),
                is_generating: Arc::new(AtomicBool::new(false)),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::pick_folder,
            commands::generate_batch_audio,
            commands::get_license_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Voice Box MM");
}
