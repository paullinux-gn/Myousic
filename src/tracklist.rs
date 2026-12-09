// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{ListScrollFlags, prelude::*};
use relm4::prelude::*;
use relm4::typed_view::grid::TypedGridView;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::AppMsg;
use crate::fl;
use crate::track_item::TrackItem;

#[derive(Debug)]
#[tracker::track]
pub struct PlaylistModel {
    #[tracker::no_eq]
    pub tracks: TypedGridView<TrackItem, gtk::NoSelection>,
    stack_visible_child: String,
    visible_search: bool,
    pub selection_mode: bool,
    all_tracks_selected: bool,
}

#[derive(Debug)]
pub enum PlaylistMsg {
    OpenFiles(Vec<TrackItem>),
    RefreshCovers(String),
    ChangeStackChild(String),
    Clear,
    AccentTrack(u32),
    ScrollTracklist(u32),
    SearchChanged(String),
    ToggleSearch,
    SelectionModeToggle,
    SelectionModeOn,
    SelectionModeOff,
    TrackSelectedSelectionMode(u32),
    RemoveTracks(Vec<usize>),
    SelectRangeTracks(u32, u32),
    ToggleSelectAllTracks,
    SetAllTracksSelect(bool),
    ToggleSpace(bool),
}

#[relm4::component(pub)]
impl Component for PlaylistModel {
    type Init = ();
    type Input = PlaylistMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
    &gtk::Box {
            set_orientation: gtk::Orientation::Vertical,

            #[name(search_bar)]
            gtk::SearchBar {
                add_css_class: "searchbar",
                #[watch]
                set_search_mode: model.visible_search,

                #[wrap(Some)]
                set_child = &gtk::SearchEntry {
                    set_hexpand: true,
                    set_placeholder_text: Some(&fl!("search-tracks")),
                    set_width_request: 300,

                    connect_search_changed[sender] => move |entry| {
                        let text = entry.text().to_string();
                        sender.input(PlaylistMsg::SearchChanged(text));
                    },

                    connect_stop_search[sender] => move |_| {
                        sender.input(PlaylistMsg::ToggleSearch);
                    },
                },
            },

            #[name(main_list_stack)]
            gtk::Stack {
                add_child = &adw::Clamp {
                    set_maximum_size: 250,
                    set_vexpand: true,
                    set_valign: gtk::Align::Fill,

                    adw::StatusPage {
                        set_icon_name: Some("audio-x-generic-symbolic"),
                        set_description: Some(&fl!("tracks-listed-here")),
                    }
                } -> {
                    set_name: "empty_playlist",
                },

                add_child = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::ScrolledWindow {
                        set_halign: gtk::Align::Fill,
                        set_vexpand: true,
                        set_hscrollbar_policy: gtk::PolicyType::Never,
                        set_vscrollbar_policy: gtk::PolicyType::Automatic,
                        set_propagate_natural_height: true,

                        #[local_ref]
                        tracks_view -> gtk::GridView {
                            add_css_class: "transparent-list",
                            set_single_click_activate: true,
                        }
                    },
                } -> {
                    set_name: "full_playlist",
                },

                #[watch]
                set_visible_child_name: &model.stack_visible_child,
            },
        },
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let tracks: TypedGridView<TrackItem, gtk::NoSelection> = TypedGridView::new();

        let model = PlaylistModel {
            tracker: 0,
            tracks,
            stack_visible_child: "empty_playlist".to_string(),
            visible_search: false,
            selection_mode: false,
            all_tracks_selected: false,
        };
        let tracks_view = &model.tracks.view;
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        self.reset();
        match message {
            PlaylistMsg::RefreshCovers(cache_id) => {
                for item in self.tracks.iter() {
                    item.borrow().refresh_cover(&cache_id);
                }
            }
            PlaylistMsg::ToggleSpace(bool) => {
                if bool {
                    self.tracks.view.inline_css("padding-bottom: 0px");
                } else {
                    self.tracks.view.inline_css("padding-bottom: 60px");
                }
            }
            PlaylistMsg::SelectRangeTracks(start_pos, end_pos) => {
                let (min, max) = if start_pos <= end_pos {
                    (start_pos, end_pos)
                } else {
                    (end_pos, start_pos)
                };

                for pos in min..=max {
                    if pos != start_pos {
                        sender.input(PlaylistMsg::TrackSelectedSelectionMode(pos));
                    }
                }
            }
            PlaylistMsg::TrackSelectedSelectionMode(idx) => {
                if let Some(item) = self.tracks.get(idx) {
                    item.borrow_mut().selected();
                }
            }
            PlaylistMsg::SetAllTracksSelect(visible) => self.set_all_tracks_selected(visible),
            PlaylistMsg::ToggleSelectAllTracks => {
                sender.input(PlaylistMsg::SetAllTracksSelect(!self.all_tracks_selected));
                if self.all_tracks_selected {
                    sender
                        .output(AppMsg::ChangeSelectAllTracksIcon(
                            "edit-select-none-symbolic".to_string(),
                        ))
                        .ok();
                } else {
                    sender
                        .output(AppMsg::ChangeSelectAllTracksIcon(
                            "edit-select-all-symbolic".to_string(),
                        ))
                        .ok();
                }
                for item in self.tracks.iter() {
                    if self.all_tracks_selected {
                        item.borrow_mut().deselect();
                    } else {
                        item.borrow_mut().select();
                    }
                }
            }
            PlaylistMsg::SelectionModeToggle => {
                if self.selection_mode {
                    sender.input(PlaylistMsg::SelectionModeOff);
                } else {
                    sender.input(PlaylistMsg::SelectionModeOn);
                }
            }
            PlaylistMsg::SelectionModeOn => {
                sender.output(AppMsg::ChangeBottomBar(false)).ok();
                self.set_selection_mode(true);
                for item in self.tracks.iter() {
                    item.borrow_mut().selected_mode();
                }
            }
            PlaylistMsg::SelectionModeOff => {
                sender.output(AppMsg::ChangeBottomBar(true)).ok();
                self.set_selection_mode(false);
                for item in self.tracks.iter() {
                    item.borrow_mut().deselect();
                    item.borrow_mut().simple_mode();
                    sender
                        .output(AppMsg::RemoveFromVecForRemove(item.borrow().position.get()))
                        .ok();
                }
            }
            PlaylistMsg::RemoveTracks(mut vec) => {
                vec.sort_unstable_by(|a, b| b.cmp(a));
                for index in vec {
                    self.tracks.remove(index as u32);
                }
                for (i, item) in self.tracks.iter().enumerate() {
                    item.borrow_mut().position.replace(i as u32);
                }
            }
            PlaylistMsg::ChangeStackChild(child) => self.set_stack_visible_child(child),
            PlaylistMsg::Clear => {
                self.tracks.clear();
            }
            PlaylistMsg::OpenFiles(items) => {
                let message = if items.is_empty() {
                    fl!("no-tracks-available").into()
                } else {
                    let len = items.len();
                    self.tracks.extend_from_iter(items);
                    if len == 1 {
                        return sender
                            .output(AppMsg::AdwToastTrackBuild(fl!("added-track").into()))
                            .unwrap();
                    } else {
                        fl!("added-tracks", "count" = len).into()
                    }
                };
                sender.output(AppMsg::AdwToastBuild(message)).unwrap();
            }
            PlaylistMsg::AccentTrack(position) => {
                if let Some(idx) = self.tracks.find(|c| c.position() == position) {
                    self.tracks.iter().for_each(|c| c.borrow().unaccent());
                    let cell = self.tracks.get(idx).unwrap();
                    cell.borrow().accent();
                }
            }
            PlaylistMsg::ScrollTracklist(position) => {
                let tracks_view = &widgets.tracks_view;
                if let Some(idx) = self.tracks.find(|c| c.position() == position) {
                    tracks_view.scroll_to(idx, ListScrollFlags::NONE, None);
                }
            }
            PlaylistMsg::SearchChanged(query) => {
                self.tracks.clear_filters();
                self.tracks.add_filter(move |item| {
                    item.info()
                        .title()
                        .to_lowercase()
                        .contains(&query.to_lowercase())
                        || item
                            .info()
                            .artist()
                            .to_lowercase()
                            .contains(&query.to_lowercase())
                        || item
                            .info()
                            .album()
                            .to_lowercase()
                            .contains(&query.to_lowercase())
                        || item
                            .info()
                            .raw_lyrics()
                            .to_lowercase()
                            .contains(&query.to_lowercase())
                        || item
                            .info()
                            .audio_extension()
                            .to_lowercase()
                            .contains(&query.to_lowercase())
                });
            }
            PlaylistMsg::ToggleSearch => {
                self.set_visible_search(!self.visible_search);
            }
        }
        self.update_view(widgets, sender);
    }
}
