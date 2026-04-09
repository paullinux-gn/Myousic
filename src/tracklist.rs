use gtk::gdk::Texture;
use gtk::{ListScrollFlags, prelude::*};
use relm4::adw::prelude::ActionRowExt;
use relm4::prelude::*;
use relm4::typed_view::grid::TypedGridView;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::AppMsg;
use crate::track_item::TrackItem;

#[derive(Debug)]
#[tracker::track]
pub struct PlaylistModel {
    #[tracker::no_eq]
    pub tracks: TypedGridView<TrackItem, gtk::NoSelection>,
    stack_visible_child: String,
    visible_search: bool,
    miniplayer_visible: bool,
    play_pause_icon: &'static str,
}

#[derive(Debug)]
pub enum PlaylistMsg {
    OpenFiles(Vec<TrackItem>),
    ChangeStackChild(String),
    Clear,
    AccentTrack(u32),
    ScrollTracklist(u32),
    SearchChanged(String),
    ToggleSearch,
    UpdateMiniPlayer(String, String, Option<Texture>),
    ToggleMiniPlayer,
    SetMiniPlayerVisibile(bool),
    Play,
    Pause,
}

#[relm4::component(pub)]
impl Component for PlaylistModel {
    type Init = ();
    type Input = PlaylistMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            #[name(search_bar)]
            gtk::SearchBar {
                #[watch]
                set_search_mode: model.visible_search,
                #[wrap(Some)]
                set_child = &gtk::SearchEntry {
                    set_hexpand: true,
                    set_placeholder_text: Some("Search tracks..."),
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
                        set_description: Some("Your tracks will be listed here."),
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
                    adw::Clamp {
                        set_valign: gtk::Align::End,
                        set_halign: gtk::Align::Fill,
                        set_maximum_size: 700,
                        gtk::Revealer {
                            #[watch]
                            set_reveal_child: model.miniplayer_visible,
                            set_transition_type: gtk::RevealerTransitionType::SlideUp,
                            adw::ActionRow {
                                set_height_request: 55,
                                add_controller = gtk::GestureClick {
                                    connect_released[sender] => move |_, _, _, _| {
                                        sender.output(AppMsg::ToggleSidebar).unwrap()
                                    }
                                },
                                add_css_class: "floating-player",
                                add_prefix = &gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    set_halign: gtk::Align::Start,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    #[name(mini_cover)]
                                    gtk::Image {
                                        add_css_class: "rounded-image",
                                        set_overflow: gtk::Overflow::Hidden,
                                        set_icon_name: Some("Vinyl"),
                                        set_pixel_size: 40,
                                        set_margin_end: 15,
                                    },
                                    gtk::Box {
                                        set_orientation: gtk::Orientation::Vertical,
                                        #[name(title)]
                                        gtk::Label {
                                            add_css_class: "large-title",
                                            set_halign: gtk::Align::Start,
                                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                                        },

                                        #[name(artist)]
                                        gtk::Label {
                                            add_css_class: "small-title",
                                            set_halign: gtk::Align::Start,
                                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                                        },
                                    }
                                },
                                add_suffix = &gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    gtk::Button {
                                        set_align: gtk::Align::Center,
                                        set_css_classes: &["circular", "flat"],
                                        set_icon_name: "media-skip-backward-symbolic",
                                        set_margin_end: 3,
                                        connect_clicked[sender] => move |_| {
                                            sender.output(AppMsg::TrackPrevious).unwrap()
                                        }
                                    },
                                    gtk::Button {
                                        set_align: gtk::Align::Center,
                                        set_css_classes: &["circular", "flat"],
                                        set_margin_end: 3,
                                        #[watch]
                                        set_icon_name: model.play_pause_icon,
                                        connect_clicked[sender] => move |_| {
                                            sender.output(AppMsg::TrackPlayPause).unwrap()
                                        }
                                    },
                                    gtk::Button {
                                        set_align: gtk::Align::Center,
                                        set_css_classes: &["circular", "flat"],
                                        set_icon_name: "media-skip-forward-symbolic",
                                        set_margin_end: 3,
                                        connect_clicked[sender] => move |_| {
                                            sender.output(AppMsg::TrackNext).unwrap()
                                        }
                                    }
                                }
                            }
                        }
                    }
                } -> {
                    set_name: "full_playlist",
                },
                #[watch]
                set_visible_child_name: &model.stack_visible_child
            }
        }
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
            miniplayer_visible: false,
            play_pause_icon: "media-playback-start-symbolic",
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
            PlaylistMsg::ChangeStackChild(child) => self.set_stack_visible_child(child),
            PlaylistMsg::Clear => {
                self.tracks.clear();
            }
            PlaylistMsg::OpenFiles(items) => {
                let message = if items.is_empty() {
                    "There are no tracks available".into()
                } else {
                    let len = items.len();
                    self.tracks.extend_from_iter(items);
                    if len == 1 {
                        return sender
                            .output(AppMsg::AdwToastTrackBuild("Added track".into()))
                            .unwrap();
                    } else {
                        format!("Added {} tracks", len).into()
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
                });
            }
            PlaylistMsg::ToggleSearch => {
                self.set_visible_search(!self.visible_search);
            }
            PlaylistMsg::ToggleMiniPlayer => {
                self.set_miniplayer_visible(!self.miniplayer_visible);
            }
            PlaylistMsg::SetMiniPlayerVisibile(visible) => {
                self.set_miniplayer_visible(visible);
            }
            PlaylistMsg::UpdateMiniPlayer(title, artist, texture) => {
                widgets.artist.set_label(&artist);
                widgets.title.set_label(&title);
                if let Some(texture) = texture {
                    widgets.mini_cover.set_paintable(Some(&texture));
                } else {
                    widgets.mini_cover.set_icon_name(Some("Vinyl"));
                }
            }
            PlaylistMsg::Play => self.set_play_pause_icon("media-playback-pause-symbolic"),
            PlaylistMsg::Pause => self.set_play_pause_icon("media-playback-start-symbolic"),
        }
        self.update_view(widgets, sender);
    }
}
