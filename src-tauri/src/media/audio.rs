/// Audio duration parsing using symphonia
use std::path::Path;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// Get audio duration in microseconds
pub fn get_duration_us(path: &str) -> u64 {
    match parse_duration(path) {
        Some(d) => d.max(1),
        None => 5_000_000, // default 5s
    }
}

fn parse_duration(path: &str) -> Option<u64> {
    let file = std::fs::File::open(path).ok()?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = Path::new(path).extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let format_opts = FormatOptions { enable_gapless: true, ..Default::default() };
    let metadata_opts = MetadataOptions::default();

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &format_opts, &metadata_opts)
        .ok()?;

    let reader = probed.format;

    // Try to get duration from track params
    for track in reader.tracks() {
        if let Some(n_frames) = track.codec_params.n_frames {
            if let Some(tb) = track.codec_params.time_base {
                let time = tb.calc_time(n_frames);
                let us = (time.seconds as f64 + time.frac) * 1_000_000.0;
                if us > 0.0 {
                    return Some(us as u64);
                }
            }
        }
    }

    None
}
