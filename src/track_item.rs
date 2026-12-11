// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::AppMsg;
use crate::backend::track_info::TrackInfo;
use crate::{AppModel, backend::cover_cache::CoverCache};

use gtk::glib::SignalHandlerId;
use gtk::prelude::*;
use relm4::{gtk::glib, prelude::*, typed_view::grid::RelmGridItem};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug)]
pub struct TrackItem {
    pub position: Rc<Cell<u32>>,
    info: Arc<TrackInfo>,
    sender: ComponentSender<AppModel>,
    signal_handler: Option<SignalHandlerId>,
    signal_handler_selection: Option<SignalHandlerId>,
    signal_handler_check_button: Option<SignalHandlerId>,
    signal_handler_selection_button: Option<SignalHandlerId>,
    signal_handler_simple_button: Option<SignalHandlerId>,
    button_widget: Option<gtk::Button>,
    select_button_widget: Option<gtk::Button>,
    cover_image: Option<gtk::Image>,
    stack: Option<gtk::Stack>,
    selection_mode: bool,
    pub selected: bool,
    selection_button: Option<gtk::CheckButton>,
}

impl PartialEq for TrackItem {
    fn eq(&self, other: &Self) -> bool {
        self.position.get() == other.position.get()
    }
}

impl Eq for TrackItem {}

impl PartialOrd for TrackItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TrackItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.position.get().cmp(&other.position.get())
    }
}

impl TrackItem {
    pub fn new(
        sender: ComponentSender<AppModel>,
        info: Arc<TrackInfo>,
        position: u32,
        selection_mode: bool,
    ) -> Self {
        TrackItem {
            position: Rc::new(Cell::new(position)),
            info,
            sender,
            signal_handler: Default::default(),
            button_widget: None,
            select_button_widget: None,
            cover_image: None,
            signal_handler_selection: Default::default(),
            signal_handler_check_button: Default::default(),
            signal_handler_selection_button: Default::default(),
            signal_handler_simple_button: Default::default(),
            stack: None,
            selection_mode,
            selected: false,
            selection_button: None,
        }
    }

    pub fn position(&self) -> u32 {
        self.position.get()
    }

    pub fn refresh_cover(&self, cache_id: &str) {
        if let Some(image) = &self.cover_image
            && self.info.cover_uuid() == Some(cache_id)
            && let Some(texture) = CoverCache::global().lock().unwrap().get_texture(cache_id)
        {
            image.set_paintable(Some(&texture));
        }
    }

    pub fn accent(&self) {
        if let Some(button) = &self.button_widget {
            button.remove_css_class("flat");
        }
    }

    pub fn unaccent(&self) {
        if let Some(button) = &self.button_widget {
            button.add_css_class("flat");
        }
    }

    pub fn info(&self) -> &Arc<TrackInfo> {
        &self.info
    }

    pub fn selected_mode(&mut self) {
        self.selection_mode = true;
        if let Some(stack) = &self.stack {
            stack.set_visible_child_name("selected_row");
        }
    }

    pub fn simple_mode(&mut self) {
        self.selection_mode = false;
        if let Some(stack) = &self.stack {
            stack.set_visible_child_name("simple_row");
        }
    }

    pub fn select(&mut self) {
        self.selected = true;
        if let Some(selection_button) = &self.selection_button
            && let Some(button) = &self.select_button_widget
        {
            selection_button.set_active(true);
            button.remove_css_class("flat");
        }
        self.sender
            .input(AppMsg::AddToVecForRemove(self.position.get()))
    }

    pub fn deselect(&mut self) {
        self.selected = false;
        if let Some(selection_button) = &self.selection_button
            && let Some(button) = &self.select_button_widget
        {
            selection_button.set_active(false);
            button.add_css_class("flat");
        }
        self.sender
            .input(AppMsg::RemoveFromVecForRemove(self.position.get()))
    }

    pub fn selected(&mut self) {
        if self.selected {
            self.deselect();
        } else {
            self.select();
        }
    }
}

#[derive(Debug)]
pub struct TrackWidgets {
    button: gtk::Button,
    title_label: gtk::Label,
    artist_label: gtk::Label,
    duration_label: gtk::Label,
    selected_title_label: gtk::Label,
    selected_artist_label: gtk::Label,
    selected_duration_label: gtk::Label,
    check_button: gtk::CheckButton,
    selected_button: gtk::Button,
    image: gtk::Image,
    gesture_click_simple: gtk::GestureClick,
    gesture_click_selected: gtk::GestureClick,
}

impl RelmGridItem for TrackItem {
    type Root = gtk::Stack;
    type Widgets = TrackWidgets;

    fn setup(item: &gtk::ListItem) -> (gtk::Stack, TrackWidgets) {
        relm4::view! {
            item.set_activatable(false),
            item.set_focusable(false),
            root = gtk::Stack {
            set_transition_type: gtk::StackTransitionType::Crossfade,
            add_child = &gtk::Box {
                #[name(button)]
                gtk::Button {
                    add_css_class: "flat",
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        #[name(image)]
                        append = &gtk::Image {
                            add_css_class: "rounded-image",
                            add_css_class: "playlist-thumbnail",
                            set_overflow: gtk::Overflow::Hidden,
                            set_icon_name: Some("Myouzic"),
                            set_margin_end: 15,
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_align: gtk::Align::Center,
                            set_width_request: 200,

                            #[name(title_label)]
                            gtk::Label {
                                add_css_class: "large-title",
                                set_halign: gtk::Align::Start,
                                set_ellipsize: gtk::pango::EllipsizeMode::End,
                            },

                            #[name(artist_label)]
                            gtk::Label {
                                add_css_class: "small-title",
                                add_css_class: "playlist-secondary-text",
                                set_halign: gtk::Align::Start,
                                set_ellipsize: gtk::pango::EllipsizeMode::End,
                            },
                        },
                        gtk::Box {
                            set_hexpand: true,
                            set_margin_end: 15
                        },
                        #[name(duration_label)]
                        gtk::Label {
                            add_css_class: "numeric",
                            add_css_class: "playlist-duration",
                            set_halign: gtk::Align::End,
                            set_margin_end: 7,
                        }
                    },
                },
            } -> {
                set_name: "simple_row"
            },
            add_child = &gtk::Box {
                #[name(selected_button)]
                gtk::Button {
                    add_css_class: "flat",
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        #[name(check_button)]
                        append = &gtk::CheckButton {
                            set_halign: gtk::Align::Fill,
                            set_valign: gtk::Align::Center,
                            add_css_class: "selection-mode",
                            set_margin_start: 4,
                            set_margin_end: 17,
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_align: gtk::Align::Center,
                            set_width_request: 200,

                            #[name(selected_title_label)]
                            gtk::Label {
                                add_css_class: "large-title",
                                set_halign: gtk::Align::Start,
                                set_ellipsize: gtk::pango::EllipsizeMode::End,
                            },

                            #[name(selected_artist_label)]
                            gtk::Label {
                                add_css_class: "small-title",
                                add_css_class: "playlist-secondary-text",
                                set_halign: gtk::Align::Start,
                                set_ellipsize: gtk::pango::EllipsizeMode::End,
                            },
                        },
                        gtk::Box {
                            set_hexpand: true,
                            set_margin_end: 15
                        },
                        #[name(selected_duration_label)]
                        gtk::Label {
                            add_css_class: "numeric",
                            add_css_class: "playlist-duration",
                            set_halign: gtk::Align::End,
                            set_margin_end: 7,
                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                        }
                    },
                }
            } -> {
                set_name: "selected_row",
            },
        }

        }

        let gesture_click_simple = gtk::GestureClick::new();
        gesture_click_simple.set_button(gtk::gdk::BUTTON_PRIMARY);
        gesture_click_simple.set_exclusive(true);
        button.add_controller(gesture_click_simple.clone());

        let gesture_click_selected = gtk::GestureClick::new();
        gesture_click_selected.set_button(gtk::gdk::BUTTON_PRIMARY);
        gesture_click_selected.set_exclusive(true);
        selected_button.add_controller(gesture_click_selected.clone());

        let widgets = TrackWidgets {
            button,
            title_label,
            artist_label,
            duration_label,
            image,
            selected_title_label,
            selected_artist_label,
            selected_duration_label,
            selected_button,
            check_button,
            gesture_click_selected,
            gesture_click_simple,
        };

        (root, widgets)
    }

    fn bind(&mut self, widgets: &mut TrackWidgets, root: &mut gtk::Stack) {
        if self.selection_mode {
            root.set_visible_child_name("selected_row");
            widgets.check_button.set_active(self.selected);
        } else {
            root.set_visible_child_name("simple_row");
        }
        widgets.title_label.set_label(self.info.title());
        widgets.artist_label.set_label(self.info.artist());
        let duration = format!(
            "{:02}:{:02}",
            &self.info.duration() / 60,
            &self.info.duration() % 60
        );
        widgets.duration_label.set_label(&duration);
        widgets.selected_title_label.set_label(self.info.title());
        widgets.selected_artist_label.set_label(self.info.artist());
        widgets.selected_duration_label.set_label(&duration);
        widgets.image.set_has_tooltip(true);
        widgets.image.set_tooltip_text(Some(self.info.album()));

        let handler_id = widgets.gesture_click_simple.connect_pressed(glib::clone!(
            #[strong(rename_to = sender)]
            self.sender,
            #[strong(rename_to = position)]
            self.position,
            move |gesture, _, _, _| {
                if let Some(event) = gesture.current_event() {
                    let modifiers = event.modifier_state();

                    if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                        sender.input(AppMsg::SelectionModeToggleWithTrack(position.get()));
                    } else {
                        sender.input(AppMsg::TrackSelected(position.get() as usize));
                    }
                }
                gesture.set_state(gtk::EventSequenceState::Claimed);
            }
        ));
        self.signal_handler = Some(handler_id);

        let signal_handler_selection =
            widgets.gesture_click_selected.connect_pressed(glib::clone!(
                #[strong(rename_to = sender)]
                self.sender,
                #[strong(rename_to = position)]
                self.position,
                move |gesture, _, _, _| {
                    if let Some(event) = gesture.current_event() {
                        let modifiers = event.modifier_state();
                        if modifiers.contains(gtk::gdk::ModifierType::SHIFT_MASK) {
                            sender.input(AppMsg::SelectRangeTracks(position.get()));
                        } else {
                            sender.input(AppMsg::TrackSelectedSelectionMode(position.get()));
                        }
                    }
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                }
            ));
        self.signal_handler_selection = Some(signal_handler_selection);

        let signal_handler_check_button = widgets.check_button.connect_activate(glib::clone!(
            #[strong(rename_to=sender)]
            self.sender,
            #[strong(rename_to=position)]
            self.position,
            move |_| {
                sender.input(AppMsg::TrackSelectedSelectionMode(position.get()));
            }
        ));
        self.signal_handler_check_button = Some(signal_handler_check_button);

        let signal_handler_selection_button =
            widgets.selected_button.connect_clicked(glib::clone!(
                #[strong(rename_to=sender)]
                self.sender,
                #[strong(rename_to=position)]
                self.position,
                move |_| {
                    sender.input(AppMsg::TrackSelectedSelectionMode(position.get()));
                }
            ));
        self.signal_handler_selection_button = Some(signal_handler_selection_button);

        let signal_handler_simple_button = widgets.button.connect_clicked(glib::clone!(
            #[strong(rename_to=sender)]
            self.sender,
            #[strong(rename_to=position)]
            self.position,
            move |_| {
                sender.input(AppMsg::TrackSelected(position.get() as usize));
            }
        ));
        self.signal_handler_simple_button = Some(signal_handler_simple_button);

        self.cover_image = Some(widgets.image.clone());
        if let Some(uuid) = self.info.cover_uuid() {
            let mut cache = CoverCache::global().lock().unwrap();
            if let Some(texture) = cache.get_texture(uuid) {
                widgets.image.set_paintable(Some(&texture));
            } else {
                widgets.image.set_icon_name(Some("Myouzic"));
            }
        }

        glib::clone!(
            #[weak(rename_to=button)]
            widgets.button,
            #[weak(rename_to=check_button)]
            widgets.check_button,
            #[weak(rename_to=select_button)]
            widgets.selected_button,
            #[strong]
            root,
            move || {
                self.select_button_widget = Some(select_button);
                self.button_widget = Some(button);
                self.selection_button = Some(check_button);
                self.stack = Some(root)
            }
        )();
    }

    fn unbind(&mut self, widgets: &mut Self::Widgets, _root: &mut Self::Root) {
        self.cover_image = None;
        if let Some(id) = self.signal_handler.take() {
            widgets.image.set_icon_name(Some("Myouzic"));
            widgets.gesture_click_simple.disconnect(id);
        }

        if let Some(id_selected) = self.signal_handler_selection.take() {
            widgets.check_button.set_active(false);
            widgets.gesture_click_selected.disconnect(id_selected);
        }

        if let Some(id_selected) = self.signal_handler_check_button.take() {
            widgets.check_button.set_active(false);
            widgets.check_button.disconnect(id_selected);
        }

        if let Some(id_selected) = self.signal_handler_selection_button.take() {
            widgets.check_button.set_active(false);
            widgets.selected_button.disconnect(id_selected);
        }

        if let Some(id_selected) = self.signal_handler_simple_button.take() {
            widgets.button.add_css_class("flat");
            widgets.button.disconnect(id_selected);
        }
    }
}
