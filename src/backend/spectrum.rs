use gst::prelude::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const BAR_COUNT: usize = 48;
const INPUT_BANDS: u32 = 512;
const NOISE_FLOOR: f32 = -65.0;

#[derive(Clone, Debug)]
pub struct Spectrum(Arc<Mutex<Option<(Instant, [f32; BAR_COUNT])>>>);

impl Default for Spectrum {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(None)))
    }
}

pub fn spectrum_filter() -> Option<gst::Element> {
    gst::ElementFactory::make("spectrum")
        .property("bands", INPUT_BANDS)
        .property("interval", 33_000_000u64)
        .property("threshold", NOISE_FLOOR as i32)
        .build()
        .ok()
}

impl Spectrum {
    pub fn listen(&self, pipeline: &gst::Element) {
        let Some(bus) = pipeline.bus() else { return };
        let spectrum = self.clone();
        bus.enable_sync_message_emission();
        bus.connect_sync_message(Some("element"), move |_, message| {
            let Some(data) = message.structure().filter(|data| data.has_name("spectrum")) else {
                return;
            };
            let Ok(magnitudes) = data.get::<gst::List>("magnitude") else {
                return;
            };
            let mut bands = [0.0f32; BAR_COUNT];
            // Use logarithmically wider groups as frequency rises, keeping bass visible.
            for (index, band) in bands.iter_mut().enumerate() {
                let edge = |i| (220f64.powf(i as f64 / BAR_COUNT as f64) - 1.0).round() as usize;
                let start = edge(index);
                let end = edge(index + 1).max(start + 1);
                let peak = magnitudes
                    .iter()
                    .skip(start)
                    .take(end - start)
                    .filter_map(|value| value.get::<f32>().ok())
                    .fold(NOISE_FLOOR, f32::max);
                *band = ((peak - NOISE_FLOOR) / 55.0).clamp(0.0, 1.0);
            }
            if let Ok(mut current) = spectrum.0.lock() {
                *current = Some((Instant::now(), bands));
            }
        });
    }

    pub fn levels(&self) -> [f32; BAR_COUNT] {
        self.0
            .lock()
            .ok()
            .and_then(|current| *current)
            .filter(|(time, _)| time.elapsed() < Duration::from_millis(250))
            .map_or([0.0; BAR_COUNT], |(_, bands)| bands)
    }
}
