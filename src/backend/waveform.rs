use gst::{glib, prelude::*};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const BARS: usize = 64;

pub fn analyze(path: &Path, duration: u64, cancelled: &AtomicBool) -> Option<[f32; BARS]> {
    if duration == 0 || cancelled.load(Ordering::Relaxed) {
        return None;
    }

    let pipeline = gst::parse::launch(
        "uridecodebin name=source caps=audio/x-raw ! audioconvert ! level name=meter ! fakesink sync=false",
    )
    .ok()?
    .downcast::<gst::Pipeline>()
    .ok()?;
    let uri = glib::filename_to_uri(path, None).ok()?;
    pipeline
        .by_name("source")?
        .set_property("uri", uri.as_str());
    let interval = gst::ClockTime::from_seconds(duration).nseconds() / BARS as u64;
    pipeline
        .by_name("meter")?
        .set_property("interval", interval);
    let bus = pipeline.bus()?;
    let started = Instant::now();
    let mut levels_db = [f64::NEG_INFINITY; BARS];
    let mut complete = false;
    if pipeline.set_state(gst::State::Playing).is_ok() {
        while !cancelled.load(Ordering::Relaxed) && started.elapsed() < Duration::from_secs(12) {
            let Some(message) = bus.timed_pop(gst::ClockTime::from_mseconds(50)) else {
                continue;
            };
            match message.view() {
                gst::MessageView::Eos(..) => {
                    complete = true;
                    break;
                }
                gst::MessageView::Error(..) => break,
                gst::MessageView::Element(..) => {
                    let Some(data) = message.structure().filter(|data| data.has_name("level"))
                    else {
                        continue;
                    };
                    let (Ok(timestamp), Ok(rms)) = (
                        data.get::<u64>("stream-time"),
                        data.get::<glib::ValueArray>("rms"),
                    ) else {
                        continue;
                    };
                    let power: f64 = rms
                        .iter()
                        .filter_map(|value| value.get::<f64>().ok())
                        .map(|db| 10.0_f64.powf(db / 10.0))
                        .sum();
                    let db = 10.0 * (power / rms.len().max(1) as f64).log10();
                    let index =
                        ((timestamp + interval / 2) / interval).min(BARS as u64 - 1) as usize;
                    levels_db[index] = levels_db[index].max(db);
                }
                _ => {}
            }
        }
    }
    let _ = pipeline.set_state(gst::State::Null);
    complete.then(|| normalize_levels(levels_db))
}

fn normalize_levels(levels_db: [f64; BARS]) -> [f32; BARS] {
    let loudest = levels_db.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if loudest < -80.0 {
        return [0.0; BARS];
    }
    // Show a 24 dB window relative to this track's loudest segment.
    levels_db.map(|db| (1.0 + (db - loudest) / 24.0).clamp(0.0, 1.0) as f32)
}

#[cfg(test)]
mod tests {
    use super::{BARS, normalize_levels};

    #[test]
    fn waveform_preserves_quiet_loud_and_silent_segments() {
        let mut measured = [f64::NEG_INFINITY; BARS];
        measured[..16].fill(-28.0);
        measured[16..32].fill(-10.0);
        measured[48..].fill(-16.0);
        let waveform = normalize_levels(measured);
        assert_eq!(waveform[0], 0.25);
        assert_eq!(waveform[16], 1.0);
        assert_eq!(waveform[32], 0.0);
        assert_eq!(waveform[48], 0.75);
        assert_eq!(normalize_levels([f64::NEG_INFINITY; BARS]), [0.0; BARS]);
    }
}
