// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::AppMsg;
use crate::{AppModel, fl};

use gtk::glib;
use gtk::glib::SignalHandlerId;
use gtk::prelude::*;
use relm4::{prelude::*, typed_view::list::RelmListItem};

#[derive(Debug)]
pub struct LyricsItem {
    position: Option<i64>,
    line_lyric: String,
    sender: ComponentSender<AppModel>,
    signal_handler: Option<SignalHandlerId>,
    line_widget: Option<gtk::Label>,
    button_widget: Option<gtk::Button>,
}

impl PartialEq for LyricsItem {
    fn eq(&self, other: &Self) -> bool {
        self.position == other.position
    }
}

impl Eq for LyricsItem {}

impl PartialOrd for LyricsItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LyricsItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.position.into_iter().cmp(other.position)
    }
}

impl LyricsItem {
    pub fn new(
        sender: ComponentSender<AppModel>,
        line_lyric: String,
        position: Option<i64>,
    ) -> Self {
        LyricsItem {
            line_lyric,
            sender,
            position,
            signal_handler: Default::default(),
            line_widget: None,
            button_widget: None,
        }
    }

    pub fn line_lyric(&self) -> &str {
        &self.line_lyric
    }

    pub fn position(&self) -> Option<i64> {
        self.position
    }

    pub fn accent(&self) {
        if let Some(line) = &self.line_widget {
            line.add_css_class("active-lyric");
            line.remove_css_class("dimmed");
        }
        if let Some(button) = &self.button_widget {
            button.remove_css_class("flat");
        }
    }

    pub fn unaccent(&self) {
        if let Some(line) = &self.line_widget {
            line.add_css_class("dimmed");
            line.remove_css_class("active-lyric");
        }
        if let Some(button) = &self.button_widget {
            button.add_css_class("flat");
        }
    }
}

#[derive(Debug)]
pub struct LyricsWidgets {
    line_label: gtk::Label,
}

impl RelmListItem for LyricsItem {
    type Root = gtk::Button;
    type Widgets = LyricsWidgets;

    fn setup(item: &gtk::ListItem) -> (gtk::Button, LyricsWidgets) {
        relm4::view! {
            item.set_activatable(false),
            item.set_focusable(false),
            root = gtk::Button {
                    set_size_request: (320, 50),
                    set_margin_start: 5,
                    set_margin_end: 5,
                    add_css_class: "flat",
                    #[name(line_label)]
                    gtk::Label {
                        add_css_class: "dimmed",
                        set_wrap: true,
                        set_wrap_mode: gtk::pango::WrapMode::WordChar,
                        set_valign: gtk::Align::Center,
                        set_halign: gtk::Align::Start,
                        set_justify: gtk::Justification::Left,
                        set_xalign: 0.0,
                        set_max_width_chars: 40,
                    }
                },
        }

        let widgets = LyricsWidgets { line_label };

        (root, widgets)
    }

    fn bind(&mut self, widgets: &mut LyricsWidgets, root: &mut gtk::Button) {
        widgets.line_label.set_label(self.line_lyric());
        let handler_id = root.connect_clicked(glib::clone!(
            #[strong(rename_to=sender)]
            self.sender,
            #[strong(rename_to=position)]
            self.position,
            move |_btn| {
                if let Some(position) = position {
                    sender.input(AppMsg::SeekPositonLyrics(position))
                } else {
                    sender.input(AppMsg::AdwToastBuild(fl!("position-not-found").into()))
                }
            }
        ));
        self.signal_handler = Some(handler_id);

        glib::clone!(
            #[strong(rename_to=button)]
            root,
            #[weak(rename_to=line)]
            widgets.line_label,
            move || {
                self.button_widget = Some(button);
                self.line_widget = Some(line);
            }
        )();
    }

    fn unbind(&mut self, _widgets: &mut Self::Widgets, root: &mut Self::Root) {
        self.unaccent();
        self.line_widget = None;
        self.button_widget = None;
        if let Some(id) = self.signal_handler.take() {
            root.disconnect(id)
        }
    }
}
