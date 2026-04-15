/// Video duration parsing — symphonia + manual MP4 mvhd fallback
use std::io::Read;
use std::path::Path;

/// Get video duration in microseconds
pub fn get_duration_us(path: &str) -> u64 {
    // Try symphonia first
    if let Some(d) = parse_via_symphonia(path) {
        return d.max(1);
    }
    // Fallback: manual MP4 header parse
    if let Some(d) = parse_mp4_mvhd(path) {
        return d.max(1);
    }
    5_000_000 // default 5s
}

fn parse_via_symphonia(path: &str) -> Option<u64> {
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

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

/// Parse MP4/MOV mvhd atom directly for duration (fallback)
fn parse_mp4_mvhd(path: &str) -> Option<u64> {
    let mut file = std::fs::File::open(path).ok()?;
    let file_size = file.metadata().ok()?.len();
    let read_size = file_size.min(50 * 1024 * 1024) as usize; // max 50MB header

    let mut data = vec![0u8; read_size];
    file.read_exact(&mut data).ok()?;

    // Find 'mvhd' atom
    let mvhd = b"mvhd";
    let idx = data.windows(4).position(|w| w == mvhd)?;

    if idx + 36 > data.len() {
        return None;
    }

    let version = data[idx + 4];
    let (timescale, duration) = if version == 0 {
        if idx + 24 > data.len() { return None; }
        let ts = u32::from_be_bytes([data[idx+16], data[idx+17], data[idx+18], data[idx+19]]);
        let dur = u32::from_be_bytes([data[idx+20], data[idx+21], data[idx+22], data[idx+23]]);
        (ts as u64, dur as u64)
    } else {
        if idx + 36 > data.len() { return None; }
        let ts = u32::from_be_bytes([data[idx+24], data[idx+25], data[idx+26], data[idx+27]]);
        let dur = u64::from_be_bytes([
            data[idx+28], data[idx+29], data[idx+30], data[idx+31],
            data[idx+32], data[idx+33], data[idx+34], data[idx+35],
        ]);
        (ts as u64, dur)
    };

    if timescale > 0 {
        let seconds = duration as f64 / timescale as f64;
        Some((seconds * 1_000_000.0) as u64)
    } else {
        None
    }
}
