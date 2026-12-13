use crate::{
    tts::{audio, engine::Engine},
    BackendState,
};
use serde::Serialize;
use std::{path::PathBuf, time::Instant};
use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
pub struct LicenseInfo {
    license: String,
    notice: String,
}

#[derive(Serialize)]
pub struct BatchResult {
    generated_files: Vec<String>,
    total_elapsed_ms: u128,
}

#[tauri::command]
pub async fn pick_folder(app: tauri::AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.to_string_lossy().into_owned())
}

#[derive(Serialize, Clone)]
struct ProgressEvent {
    percent: u8,
    current_file: String,
    status_message: String,
}

fn emit_progress(app: &tauri::AppHandle, event: ProgressEvent) -> Result<(), String> {
    app.emit("synthesis-progress", event)
        .map_err(|error| error.to_string())
}

fn validate_base_filename(value: &str) -> Result<(), String> {
    if value.trim().is_empty()
        || value == "."
        || value == ".."
        || value.contains('/')
        || value.contains('\\')
    {
        return Err(
            "base_filename must be a non-empty filename without path separators".to_owned(),
        );
    }
    Ok(())
}

#[tauri::command]
pub fn generate_batch_audio(
    app: tauri::AppHandle,
    state: State<'_, BackendState>,
    text: String,
    voice: String,
    speed: f32,
    output_dir: String,
    base_filename: String,
    format: String,
) -> Result<BatchResult, String> {
    let start = Instant::now();
    if !speed.is_finite() || speed <= 0.0 {
        return Err("speed must be finite and greater than zero".into());
    }
    validate_base_filename(&base_filename)?;
    let extension = match format.to_ascii_lowercase().as_str() {
        "wav" => "wav",
        "mp3" => "mp3",
        _ => return Err("format must be `wav` or `mp3`".into()),
    };
    // Python-compatible text segmentation is synthesized and stitched by Engine into one file.
    let output_dir = PathBuf::from(output_dir);
    std::fs::create_dir_all(&output_dir)
        .map_err(|error| format!("could not create output folder: {error}"))?;
    let mut generated_files = Vec::with_capacity(1);
    let mut engines = state
        .engines
        .lock()
        .map_err(|_| "synthesis engine cache lock was poisoned")?;
    if !engines.contains_key(&voice) {
        engines.insert(
            voice.clone(),
            Engine::load(&state.resources_dir, &voice, 4).map_err(|error| error.to_string())?,
        );
    }
    let path = output_dir.join(format!("{base_filename}.{extension}"));
    let current_file = path.to_string_lossy().into_owned();
    emit_progress(
        &app,
        ProgressEvent {
            percent: 0,
            current_file: current_file.clone(),
            status_message: "Preparing full-text synthesis".into(),
        },
    )?;
    emit_progress(
        &app,
        ProgressEvent {
            percent: 10,
            current_file: current_file.clone(),
            status_message: "Synthesizing full text into one audio file".into(),
        },
    )?;
    let engine = engines.get_mut(&voice).expect("engine inserted above");
    let samples = engine
        .synthesize(&text, speed)
        .map_err(|error| error.to_string())?;
    emit_progress(
        &app,
        ProgressEvent {
            percent: 85,
            current_file: current_file.clone(),
            status_message: "Writing audio file".into(),
        },
    )?;
    let export_result = if extension == "wav" {
        audio::write_wav(&path, &samples)
    } else {
        audio::write_mp3(&path, &samples)
    };
    export_result.map_err(|error| error.to_string())?;
    app.asset_protocol_scope()
        .allow_file(&path)
        .map_err(|error| {
            format!("could not grant preview access to the generated file: {error}")
        })?;
    generated_files.push(current_file.clone());
    emit_progress(
        &app,
        ProgressEvent {
            percent: 100,
            current_file,
            status_message: "Finished full-text synthesis".into(),
        },
    )?;

    Ok(BatchResult {
        generated_files,
        total_elapsed_ms: start.elapsed().as_millis(),
    })
}

#[tauri::command]
pub fn get_license_info(state: State<'_, BackendState>) -> Result<LicenseInfo, String> {
    let license = std::fs::read_to_string(state.resources_dir.join("LICENSE"))
        .map_err(|error| format!("could not read bundled LICENSE: {error}"))?;
    let notice = std::fs::read_to_string(state.resources_dir.join("NOTICE"))
        .map_err(|error| format!("could not read bundled NOTICE: {error}"))?;
    Ok(LicenseInfo { license, notice })
}
