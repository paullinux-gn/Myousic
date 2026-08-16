// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{app::RepeatStage, backend::track_info::TrackInfo};
use std::sync::Arc;

#[derive(Debug)]
pub struct Playlist {
    pub main_list: Vec<Arc<TrackInfo>>,
    pub current_track: usize,
}

impl Playlist {
    pub fn new(main_list: Vec<Arc<TrackInfo>>, current_track: usize) -> Self {
        Playlist {
            main_list,
            current_track,
        }
    }

    pub fn track_next(&mut self, stage: &RepeatStage) {
        let index_next = self.current_track + 1;
        if index_next < self.main_list.len() {
            self.set_current_track(index_next);
        } else if stage == &RepeatStage::RepeatPlaylist {
            self.set_current_track(0)
        }
    }

    pub fn track_previous(&mut self, stage: &RepeatStage) {
        let index_next = self.current_track as i32 - 1;
        if index_next >= 0 {
            self.current_track = index_next as usize;
        } else if stage == &RepeatStage::RepeatPlaylist {
            self.set_current_track(self.main_list.len() - 1)
        }
    }

    pub fn get_track(&self) -> Option<&TrackInfo> {
        // Avoid rust panic, if .txt file in the /state was changed
        if self.current_track <= self.main_list.len() {
            return Some(&self.main_list[self.current_track]);
        }
        None
    }

    pub fn remove_tracks_by_indices(&mut self, mut indices: Vec<usize>) -> usize {
        indices.sort_unstable_by(|a, b| b.cmp(a));

        let removed_before_current = indices
            .iter()
            .filter(|&idx| idx < &self.current_track)
            .count();

        for idx in indices {
            self.main_list.remove(idx);
        }

        removed_before_current
    }

    pub fn recount_current_track(&mut self, removed_before_current: usize) {
        self.current_track = self.current_track.saturating_sub(removed_before_current);

        if !self.main_list.is_empty() && self.current_track >= self.main_list.len() {
            self.current_track = self.main_list.len() - 1;
        }
    }

    pub fn set_current_track(&mut self, new_index: usize) {
        self.current_track = new_index
    }
}
