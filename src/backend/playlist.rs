use crate::backend::track_info::TrackInfo;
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

    pub fn track_next(&mut self) {
        let index_next = self.current_track + 1;
        if index_next < self.main_list.len() {
            self.current_track = index_next;
        }
    }

    pub fn track_previous(&mut self) {
        let index_next = self.current_track as i32 - 1;
        if index_next >= 0 {
            self.current_track = index_next as usize;
        }
    }

    pub fn get_track(&self) -> &TrackInfo {
        &self.main_list[self.current_track]
    }

    pub fn set_current_track(&mut self, new_index: usize) {
        self.current_track = new_index
    }
}
