// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::AppMsg;
use crate::{AppModel, fl};

use std::cell::Cell;

use gtk::glib;
use gtk::glib::SignalHandlerId;
use gtk::prelude::*;
use relm4::{prelude::*, typed_view::list::RelmListItem};

#[derive(Debug)]
pub struct LyricsItem {
    position: Option<f64>,
    active: Cell<bool>,
    line_lyric: String,
    sender: ComponentSender<AppModel>,
    signal_handler: Option<SignalHandlerId>,
    button_widget: Option<gtk::Button>,
}

impl PartialEq for LyricsItem {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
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
        match (self.position, other.position) {
            (Some(left), Some(right)) => left.total_cmp(&right),
            _ => self.position.is_some().cmp(&other.position.is_some()),
        }
    }
}

impl LyricsItem {
    pub fn new(
        sender: ComponentSender<AppModel>,
        line_lyric: String,
        position: Option<f64>,
    ) -> Self {
        LyricsItem {
            line_lyric,
            sender,
            position,
            active: Cell::new(false),
            signal_handler: Default::default(),
            button_widget: None,
        }
    }

    pub fn line_lyric(&self) -> &str {
        &self.line_lyric
    }

    pub fn position(&self) -> Option<f64> {
        self.position
    }

    pub fn row_widget(&self) -> Option<gtk::Button> {
        self.button_widget.clone()
    }

    pub fn is_active(&self) -> bool {
        self.active.get()
    }

    pub fn accent(&self) {
        self.active.set(true);
        self.update_style();
    }

    pub fn unaccent(&self) {
        self.active.set(false);
        self.update_style();
    }

    fn update_style(&self) {
        if let Some(button) = &self.button_widget {
            if self.active.get() {
                button.add_css_class("active-lyric");
            } else {
                button.remove_css_class("active-lyric");
            }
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
                    set_css_classes: &["flat", "lyric-row"],
                    #[name(line_label)]
                    gtk::Label {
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

        self.button_widget = Some(root.clone());
        self.update_style();
    }

    fn unbind(&mut self, widgets: &mut Self::Widgets, root: &mut Self::Root) {
        widgets.line_label.set_opacity(1.0);
        root.remove_css_class("active-lyric");
        self.button_widget = None;
        if let Some(id) = self.signal_handler.take() {
            root.disconnect(id)
        }
    }
}

pub fn setup_text_fade(scroller: &gtk::ScrolledWindow, list: &gtk::ListView) {
    let pending = std::rc::Rc::new(Cell::new(false));
    let scroller_weak = scroller.downgrade();
    let list_weak = list.downgrade();
    let queue_update = move || {
        if pending.replace(true) {
            return;
        }
        let pending = pending.clone();
        let scroller = scroller_weak.clone();
        let list = list_weak.clone();
        glib::idle_add_local_once(move || {
            pending.set(false);
            if let (Some(scroller), Some(list)) = (scroller.upgrade(), list.upgrade()) {
                update_text_fade(&scroller, &list);
            }
        });
    };
    let adjustment = scroller.vadjustment();
    adjustment.connect_value_changed({
        let queue_update = queue_update.clone();
        move |_| queue_update()
    });
    adjustment.connect_changed({
        let queue_update = queue_update.clone();
        move |_| queue_update()
    });
    scroller.connect_map(move |_| queue_update());
}

fn update_text_fade(scroller: &gtk::ScrolledWindow, list: &gtk::ListView) {
    let height = scroller.height() as f32;
    if height <= 0.0 {
        return;
    }
    let fade_in_distance = (height * 0.18).min(76.0);
    let fade_out_distance = height / 2.0;
    for row in std::iter::successors(list.first_child(), gtk::Widget::next_sibling) {
        let Some(button) = row.first_child().and_downcast::<gtk::Button>() else {
            continue;
        };
        let Some(label) = button.child().and_downcast::<gtk::Label>() else {
            continue;
        };
        if let Some(bounds) = label.compute_bounds(scroller) {
            let center = bounds.y() + bounds.height() / 2.0;
            let progress = if button.has_css_class("active-lyric") {
                1.0
            } else if center < fade_out_distance {
                // Dim a line as soon as it moves above the active lyric.
                (center / fade_out_distance).clamp(0.0, 1.0).powi(3)
            } else {
                ((height - center) / fade_in_distance).clamp(0.0, 1.0)
            };
            let opacity = f64::from(0.06 + 0.94 * progress);
            if (label.opacity() - opacity).abs() > 0.005 {
                label.set_opacity(opacity);
            }
        }
    }
}
