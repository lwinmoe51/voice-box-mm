use crate::tts::audio::SAMPLE_RATE;
use crate::tts::pipeline::text_to_token_ids;
use once_cell::sync::OnceCell;
use ort::{
    environment::Environment,
    session::{Session, SessionOutputs},
    value::Tensor,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    error::Error,
    fmt,
    path::{Path, PathBuf},
};

const MAX_DURATION_SUM: usize = 20_000;
const MIN_AUDIO_SAMPLES: usize = 2_400;
const INTER_CHUNK_SILENCE: usize = 4_800;
static ORT_ENVIRONMENT: OnceCell<Environment> = OnceCell::new();

#[derive(Debug)]
pub struct EngineError(String);

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for EngineError {}

fn failure(message: impl Into<String>) -> EngineError {
    EngineError(message.into())
}

/// Initialize ONNX Runtime once, preferring the packaged resource path.
pub fn initialize_ort(resources_dir: &Path) -> Result<&'static Environment, Box<dyn Error>> {
    if let Some(environment) = ORT_ENVIRONMENT.get() {
        return Ok(environment);
    }
    let mut candidates = vec![resources_dir.join("onnxruntime.dll")];
    if let Some(exe_dir) = std::env::current_exe()?.parent() {
        candidates.push(exe_dir.join("onnxruntime.dll"));
        candidates.push(exe_dir.join("resources/onnxruntime.dll"));
    }
    candidates.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join("onnxruntime.dll"),
    );
    let path = candidates
        .into_iter()
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| failure("onnxruntime.dll not found in resources or beside executable"))?;
    let environment = ort::init_from(path)
        .map_err(|error| failure(format!("ONNX Runtime DLL load failed: {error}")))?
        .build()
        .map_err(|error| failure(format!("ONNX Runtime initialization failed: {error}")))?;
    let _ = ORT_ENVIRONMENT.set(environment);
    Ok(ORT_ENVIRONMENT
        .get()
        .expect("environment was just initialized"))
}

#[derive(Deserialize)]
struct VoiceMetadata {
    sample_rate: u32,
    centers: Vec<usize>,
    styles: Vec<Vec<f32>>,
    vocab: HashMap<String, i64>,
}

pub struct Engine {
    encoder: Session,
    decoder: Session,
    metadata: VoiceMetadata,
    resources_dir: PathBuf,
}

impl Engine {
    pub fn load(
        resources_dir: impl AsRef<Path>,
        voice: &str,
        threads: usize,
    ) -> Result<Self, Box<dyn Error>> {
        if threads == 0 {
            return Err(failure("CPU thread count must be at least 1").into());
        }
        if !matches!(voice, "shoon" | "thazin" | "ko-banyar" | "htet-myat") {
            return Err(failure(format!("unknown voice `{voice}`")).into());
        }
        let resources_dir = resources_dir.as_ref().to_path_buf();
        let environment = initialize_ort(&resources_dir)?;
        let voice_dir = resources_dir.join("onnx").join(voice);
        let metadata: VoiceMetadata =
            serde_json::from_slice(&std::fs::read(voice_dir.join("voice.json"))?)?;
        if metadata.sample_rate != SAMPLE_RATE {
            return Err(failure(format!("voice sample rate must be {SAMPLE_RATE} Hz")).into());
        }
        if metadata.centers.len() != metadata.styles.len()
            || metadata.styles.iter().any(|style| style.len() != 256)
        {
            return Err(
                failure("voice style metadata must contain one 256-value row per center").into(),
            );
        }
        let encoder = Session::builder(environment)?
            .with_intra_threads(threads)?
            .with_inter_threads(1)?
            .commit_from_file(voice_dir.join("encoder.onnx"))?;
        let decoder = Session::builder(environment)?
            .with_intra_threads(threads)?
            .with_inter_threads(1)?
            .commit_from_file(voice_dir.join("decoder.onnx"))?;
        Ok(Self {
            encoder,
            decoder,
            metadata,
            resources_dir,
        })
    }

    pub fn synthesize(&mut self, text: &str, speed: f32) -> Result<Vec<f32>, Box<dyn Error>> {
        self.synthesize_with_progress(text, speed, |_, _| {})
    }

    pub fn synthesize_with_progress<F>(
        &mut self,
        text: &str,
        speed: f32,
        mut on_piece: F,
    ) -> Result<Vec<f32>, Box<dyn Error>>
    where
        F: FnMut(usize, usize),
    {
        if !speed.is_finite() || speed <= 0.0 {
            return Err(failure("speed must be a finite number greater than zero").into());
        }
        let chunks = text_to_token_ids(text, &self.metadata.vocab, &self.resources_dir, true)?;
        let mut audio = Vec::new();
        let total_chunks = chunks.len();
        for (index, tokens) in chunks.into_iter().enumerate() {
            if !audio.is_empty() {
                audio.resize(audio.len() + INTER_CHUNK_SILENCE, 0.0);
            }
            let samples = self.synthesize_chunk(&tokens, speed)?;
            audio.extend(samples);
            on_piece(index + 1, total_chunks);
        }
        for sample in &mut audio {
            *sample = sample.clamp(-1.0, 1.0);
        }
        Ok(audio)
    }

    /// Synthesize one already-tokenized piece without adding inter-piece silence.
    pub fn synthesize_token_ids(
        &mut self,
        phoneme_ids: &[i64],
        speed: f32,
    ) -> Result<Vec<f32>, Box<dyn Error>> {
        if !speed.is_finite() || speed <= 0.0 {
            return Err(failure("speed must be a finite number greater than zero").into());
        }
        if phoneme_ids.is_empty() || phoneme_ids.len() > 508 {
            return Err(failure("phoneme token count must be between 1 and 508").into());
        }
        let mut samples = self.synthesize_chunk(phoneme_ids, speed)?;
        for sample in &mut samples {
            *sample = sample.clamp(-1.0, 1.0);
        }
        Ok(samples)
    }

    fn synthesize_chunk(
        &mut self,
        phonemes: &[i64],
        speed: f32,
    ) -> Result<Vec<f32>, Box<dyn Error>> {
        let style_index = self
            .metadata
            .centers
            .iter()
            .enumerate()
            .min_by_key(|(_, center)| center.abs_diff(phonemes.len()))
            .map(|(index, _)| index)
            .ok_or_else(|| failure("voice has no style centers"))?;
        let style = Tensor::from_array(([1usize, 256], self.metadata.styles[style_index].clone()))?;
        let mut tokens = Vec::with_capacity(phonemes.len() + 2);
        tokens.push(0i64);
        tokens.extend_from_slice(phonemes);
        tokens.push(0i64);
        let tokens = Tensor::from_array(([1usize, tokens.len()], tokens))?;
        let outputs = self
            .encoder
            .run(ort::inputs!["tokens" => tokens, "style" => style])?;
        let durations = extract_i64(&outputs, "durations")?;
        let prosody = extract_f32(&outputs, "prosody")?;
        let encoded_text = extract_f32(&outputs, "text")?;
        if durations.is_empty() || durations.iter().any(|&duration| duration < 1) {
            return Err(
                failure("encoder returned an empty duration tensor or a duration below 1").into(),
            );
        }
        let original_sum = durations
            .iter()
            .try_fold(0usize, |sum, &duration| sum.checked_add(duration as usize))
            .ok_or_else(|| failure("encoder duration sum overflowed"))?;
        if original_sum == 0 || original_sum > MAX_DURATION_SUM {
            return Err(failure("encoder duration sum is outside [1, 20000]").into());
        }
        let expanded_durations: Vec<usize> = durations
            .iter()
            .map(|&duration| ((duration as f64 / speed as f64).round() as usize).max(1))
            .collect();
        let duration_sum = expanded_durations
            .iter()
            .try_fold(0usize, |sum, &duration| sum.checked_add(duration))
            .ok_or_else(|| failure("speed-adjusted duration sum overflowed"))?;
        if duration_sum == 0 || duration_sum > MAX_DURATION_SUM {
            return Err(failure("speed-adjusted duration sum is outside [1, 20000]").into());
        }
        let prosody_expanded =
            expand_channels(&prosody, 640, durations.len(), &expanded_durations)?;
        let text_expanded =
            expand_channels(&encoded_text, 512, durations.len(), &expanded_durations)?;
        let prosody_tensor = Tensor::from_array(([1usize, 640, duration_sum], prosody_expanded))?;
        let text_tensor = Tensor::from_array(([1usize, 512, duration_sum], text_expanded))?;
        let style = Tensor::from_array(([1usize, 256], self.metadata.styles[style_index].clone()))?;
        let decoded = self.decoder.run(
            ort::inputs!["prosody" => prosody_tensor, "text" => text_tensor, "style" => style],
        )?;
        let (_, samples) = decoded["audio"].try_extract_tensor::<f32>()?;
        if samples.len() < MIN_AUDIO_SAMPLES || samples.iter().any(|sample| !sample.is_finite()) {
            return Err(failure("decoder output is too short or contains NaN/Inf").into());
        }
        Ok(samples.to_vec())
    }
}

fn extract_i64(outputs: &SessionOutputs<'_>, name: &str) -> Result<Vec<i64>, Box<dyn Error>> {
    Ok(outputs[name].try_extract_tensor::<i64>()?.1.to_vec())
}

fn extract_f32(outputs: &SessionOutputs<'_>, name: &str) -> Result<Vec<f32>, Box<dyn Error>> {
    Ok(outputs[name].try_extract_tensor::<f32>()?.1.to_vec())
}

fn expand_channels(
    data: &[f32],
    channels: usize,
    token_count: usize,
    durations: &[usize],
) -> Result<Vec<f32>, Box<dyn Error>> {
    if durations.len() != token_count || data.len() != channels * token_count {
        return Err(failure(
            "encoder output tensor shape does not match expected channel/token dimensions",
        )
        .into());
    }
    let frame_count: usize = durations.iter().sum();
    let mut expanded = Vec::with_capacity(channels * frame_count);
    for channel in 0..channels {
        for (token, &duration) in durations.iter().enumerate() {
            expanded.extend(std::iter::repeat_n(
                data[channel * token_count + token],
                duration,
            ));
        }
    }
    Ok(expanded)
}
