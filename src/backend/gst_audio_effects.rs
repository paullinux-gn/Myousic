// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gst::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Debug)]
pub struct GstAudioEffects {
    rg_filter_bin: gst::Element,
    rg_volume: gst::Element,
    capsfilter: gst::Element,
    is_mono: Cell<bool>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Copy)]
pub enum ReplayGainMode {
    Off,
    Track,
    Album,
}

impl Default for ReplayGainMode {
    fn default() -> Self {
        ReplayGainMode::Track
    }
}

impl GstAudioEffects {
    pub fn new() -> Result<GstAudioEffects, Box<dyn std::error::Error>> {
        let rg_volume = gst::ElementFactory::make_with_name("rgvolume", Some("rg volume"))?;
        let rg_limiter = gst::ElementFactory::make_with_name("rglimiter", Some("rg limiter"))?;
        let capsfilter = gst::ElementFactory::make_with_name("capsfilter", Some("caps filter"))?;

        let filter_bin = gst::Bin::builder().name("filter bin").build();
        filter_bin.add_many([&rg_volume, &rg_limiter, &capsfilter])?;

        gst::Element::link_many([&rg_volume, &rg_limiter, &capsfilter])?;

        let pad_sink = rg_volume.static_pad("sink").unwrap();
        let ghost_sink = gst::GhostPad::with_target(&pad_sink)?;
        filter_bin.add_pad(&ghost_sink)?;

        let pad_src = capsfilter.static_pad("src").unwrap();
        let ghost_src = gst::GhostPad::with_target(&pad_src)?;
        filter_bin.add_pad(&ghost_src)?;

        Ok(Self {
            rg_filter_bin: filter_bin.upcast(),
            rg_volume,
            capsfilter,
            is_mono: Cell::new(false),
        })
    }

    pub fn set_mode(&self, playbin: gst::Element, replaygain: ReplayGainMode) {
        let identity = gst::ElementFactory::make_with_name("identity", None).unwrap();

        let (filter, album_mode) = match replaygain {
            ReplayGainMode::Album => (self.rg_filter_bin.as_ref(), true),
            ReplayGainMode::Track => (self.rg_filter_bin.as_ref(), false),
            ReplayGainMode::Off => (&identity, true),
        };

        self.rg_volume.set_property("album-mode", album_mode);
        self.update_caps();
        playbin.set_property("audio-filter", filter);
    }

    pub fn set_mono(&self, playbin: gst::Element, mono: bool) {
        self.is_mono.set(mono);
        self.update_caps();
        playbin.set_property("audio-filter", &self.rg_filter_bin);
    }

    fn update_caps(&self) {
        let caps = if self.is_mono.get() {
            gst::Caps::builder("audio/x-raw")
                .field("channels", 1i32)
                .build()
        } else {
            gst::Caps::new_any()
        };

        self.capsfilter.set_property("caps", caps);
    }
}
