use std::{error::Error, path::PathBuf};
use voice_box_mm_lib::tts::{audio, engine::Engine};

struct Options {
    voice: String,
    text: String,
    speed: f32,
    threads: usize,
    output: PathBuf,
}

fn parse_args() -> Result<Options, Box<dyn Error>> {
    let mut voice = "shoon".to_owned();
    let mut text = None;
    let mut speed = 1.0f32;
    let mut threads = 4usize;
    let mut output = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("missing value after {flag}"))?;
        match flag.as_str() {
            "--voice" => voice = value,
            "--text" => text = Some(value),
            "--speed" => speed = value.parse()?,
            "--threads" => threads = value.parse()?,
            "--output" => output = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown argument `{flag}`\nUsage: tts_cli [--voice shoon|thazin|ko-banyar|htet-myat] --text TEXT [--speed 1.0] [--threads 4] --output FILE.wav|FILE.mp3").into()),
        }
    }
    Ok(Options {
        voice,
        text: text.ok_or("--text is required")?,
        speed,
        threads,
        output: output.ok_or("--output is required")?,
    })
}

fn resources_dir() -> PathBuf {
    if let Some(executable_dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(PathBuf::from))
    {
        let bundled = executable_dir.join("resources");
        if bundled.is_dir() {
            return bundled;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources")
}

fn run() -> Result<(), Box<dyn Error>> {
    let options = parse_args()?;
    let extension = options
        .output
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !extension.eq_ignore_ascii_case("wav") && !extension.eq_ignore_ascii_case("mp3") {
        return Err("--output must end in .wav or .mp3".into());
    }
    if let Some(parent) = options
        .output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    let resources = resources_dir();
    let mut engine = Engine::load(&resources, &options.voice, options.threads)?;
    let samples = engine.synthesize(&options.text, options.speed)?;
    if extension.eq_ignore_ascii_case("wav") {
        audio::write_wav(&options.output, &samples)?;
    } else {
        audio::write_mp3(&options.output, &samples)?;
    }
    println!(
        "Wrote {} samples ({:.2} seconds) to {}",
        samples.len(),
        samples.len() as f64 / audio::SAMPLE_RATE as f64,
        options.output.display()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("tts_cli: {error}");
        std::process::exit(1);
    }
}
