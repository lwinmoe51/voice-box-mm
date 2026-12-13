use crate::{
    tts::{audio, engine::Engine},
    BackendState,
};
use serde::Serialize;
use std::{
    any::Any,
    panic::{catch_unwind, AssertUnwindSafe},
    path::PathBuf,
    sync::{atomic::Ordering, Arc, Mutex},
    time::Instant,
};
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
pub async fn generate_batch_audio(
    app: tauri::AppHandle,
    state: State<'_, BackendState>,
    text: String,
    voice: String,
    speed: f32,
    output_dir: String,
    base_filename: String,
    format: String,
) -> Result<BatchResult, String> {
    if !speed.is_finite() || speed <= 0.0 {
        return Err("speed must be finite and greater than zero".into());
    }
    validate_base_filename(&base_filename)?;
    let extension = match format.to_ascii_lowercase().as_str() {
        "wav" => "wav",
        "mp3" => "mp3",
        _ => return Err("format must be `wav` or `mp3`".into()),
    };
    state
        .is_generating
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map_err(|_| "Another synthesis is already in progress".to_owned())?;
    let lease = GenerationLease(Arc::clone(&state.is_generating));
    let resources_dir = state.resources_dir.clone();
    let engines = Arc::clone(&state.engines);
    let panic_engines = Arc::clone(&engines);
    tauri::async_runtime::spawn_blocking(move || {
        let _lease = lease;
        match catch_unwind(AssertUnwindSafe(|| {
            generate_audio_blocking(
                app,
                resources_dir,
                engines,
                text,
                voice,
                speed,
                PathBuf::from(output_dir),
                base_filename,
                extension,
            )
        })) {
            Ok(result) => result,
            Err(payload) => {
                // A panic while using an engine poisons its cache lock and may leave the
                // session unusable. Recover the lock and discard cached sessions.
                panic_engines
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .clear();
                Err(format!(
                    "synthesis worker panicked: {}",
                    panic_message(payload)
                ))
            }
        }
    })
    .await
    .map_err(|error| format!("synthesis worker failed: {error}"))?
}

struct GenerationLease(Arc<std::sync::atomic::AtomicBool>);

impl Drop for GenerationLease {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else if let Some(message) = payload.downcast_ref::<&'static str>() {
        (*message).to_owned()
    } else {
        "unknown panic payload".to_owned()
    }
}

#[allow(clippy::too_many_arguments)]
fn generate_audio_blocking(
    app: tauri::AppHandle,
    resources_dir: PathBuf,
    engines: Arc<Mutex<std::collections::HashMap<String, Engine>>>,
    text: String,
    voice: String,
    speed: f32,
    output_dir: PathBuf,
    base_filename: String,
    extension: &str,
) -> Result<BatchResult, String> {
    let start = Instant::now();
    std::fs::create_dir_all(&output_dir)
        .map_err(|error| format!("could not create output folder: {error}"))?;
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
    let mut engines = engines
        .lock()
        .map_err(|_| "synthesis engine cache lock was poisoned".to_owned())?;
    if !engines.contains_key(&voice) {
        engines.insert(
            voice.clone(),
            Engine::load(&resources_dir, &voice, 4).map_err(|error| error.to_string())?,
        );
    }
    emit_progress(
        &app,
        ProgressEvent {
            percent: 5,
            current_file: current_file.clone(),
            status_message: "Synthesizing full text into one audio file".into(),
        },
    )?;
    let engine = engines.get_mut(&voice).expect("engine inserted above");
    let samples = engine
        .synthesize_with_progress(&text, speed, |piece, total| {
            let percent = 5 + ((piece * 75) / total.max(1)) as u8;
            let _ = emit_progress(
                &app,
                ProgressEvent {
                    percent,
                    current_file: current_file.clone(),
                    status_message: if total > 1 {
                        format!("Synthesizing piece {piece} of {total}")
                    } else {
                        "Synthesizing full text".into()
                    },
                },
            );
        })
        .map_err(|error| error.to_string())?;
    drop(engines);
    emit_progress(
        &app,
        ProgressEvent {
            percent: 85,
            current_file: current_file.clone(),
            status_message: "Writing audio file".into(),
        },
    )?;
    if extension == "wav" {
        audio::write_wav(&path, &samples)
    } else {
        audio::write_mp3(&path, &samples)
    }
    .map_err(|error| error.to_string())?;
    app.asset_protocol_scope()
        .allow_file(&path)
        .map_err(|error| {
            format!("could not grant preview access to the generated file: {error}")
        })?;
    emit_progress(
        &app,
        ProgressEvent {
            percent: 100,
            current_file: current_file.clone(),
            status_message: "Finished full-text synthesis".into(),
        },
    )?;
    Ok(BatchResult {
        generated_files: vec![current_file],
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
