use std::error::Error;
use std::path::Path;

pub const SAMPLE_RATE: u32 = 24_000;

pub fn write_wav(path: &Path, samples: &[f32]) -> Result<(), Box<dyn Error>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
        writer.write_sample(value)?;
    }
    writer.finalize()?;
    Ok(())
}

pub fn write_mp3(path: &Path, samples: &[f32]) -> Result<(), Box<dyn Error>> {
    use mp3lame_encoder::{Bitrate, Builder, FlushNoGap, MonoPcm, Quality};

    let error = |message: String| std::io::Error::other(message);
    let mut encoder = Builder::new()
        .ok_or_else(|| error("could not create MP3 encoder".to_owned()))?
        .with_num_channels(1)
        .map_err(|e| error(e.to_string()))?
        .with_sample_rate(SAMPLE_RATE)
        .map_err(|e| error(e.to_string()))?
        .with_brate(Bitrate::Kbps128)
        .map_err(|e| error(e.to_string()))?
        .with_quality(Quality::Best)
        .map_err(|e| error(e.to_string()))?
        .build()
        .map_err(|e| error(e.to_string()))?;
    let mut encoded = Vec::with_capacity(mp3lame_encoder::max_required_buffer_size(samples.len()));
    let count = encoder
        .encode(MonoPcm(samples), encoded.spare_capacity_mut())
        .map_err(|e| error(e.to_string()))?;
    // The encoder initialized exactly `count` bytes in spare capacity.
    unsafe { encoded.set_len(count) };
    let remaining = encoder
        .flush::<FlushNoGap>(encoded.spare_capacity_mut())
        .map_err(|e| error(e.to_string()))?;
    // The flush likewise initialized exactly `remaining` bytes.
    unsafe { encoded.set_len(encoded.len() + remaining) };
    std::fs::write(path, encoded)?;
    Ok(())
}
