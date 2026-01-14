use crate::track_item::TrackItem;

#[derive(Debug)]
pub struct Playlist {
    pub main_list: Vec<TrackItem>,
    pub current_track: usize,
}

impl Playlist {
    pub fn new(main_list: Vec<TrackItem>) -> Self {
        Playlist {
            main_list,
            current_track: 0,
        }
    }

    pub fn track_next(&mut self) -> Option<&TrackItem> {
        let index_next = self.current_track + 1;
        if index_next + 1 < self.main_list.len() {
            self.current_track = index_next;
            return Some(self.get_track());
        }
        None
    }

    pub fn track_previous(&mut self) -> Option<&TrackItem> {
        let index_next = self.current_track as i32 - 1;
        if index_next >= 0 {
            self.current_track = index_next as usize;
            return Some(self.get_track());
        }
        None
    }

    pub fn get_track(&self) -> &TrackItem {
        &self.main_list[self.current_track]
    }

    pub fn set_current_track(&mut self, new_index: usize) {
        self.current_track = new_index
    }
}
