use crate::AppModel;
use crate::app::AppMsg;

use gtk::glib;
use gtk::glib::SignalHandlerId;
use gtk::prelude::*;
use relm4::{prelude::*, typed_view::list::RelmListItem};

//FINISHME: Add sync lyric
#[derive(Debug)]
pub struct LyricsItem {
    position: Option<f64>,
    line_lyric: String,
    sender: ComponentSender<AppModel>,
    signal_handler: Option<SignalHandlerId>,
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
            signal_handler: Default::default(),
        }
    }

    pub fn line_lyric(&self) -> &str {
        &self.line_lyric
    }
}

#[derive(Debug)]
pub struct LyricsWidgets {
    line_label: gtk::Label,
    button: gtk::Button,
}

impl RelmListItem for LyricsItem {
    type Root = gtk::Box;
    type Widgets = LyricsWidgets;

    fn setup(item: &gtk::ListItem) -> (gtk::Box, LyricsWidgets) {
        relm4::view! {
            item.set_activatable(false),
            item.set_focusable(false),
            root = gtk::Box {
                #[name(button)]
                gtk::Button {
                    set_size_request: (325, 60),
                    set_margin_start: 10,
                    add_css_class: "flat",
                    #[name(line_label)]
                    gtk::Label {
                        set_wrap: true,
                        set_wrap_mode: gtk::pango::WrapMode::WordChar,
                        set_align: gtk::Align::Center,
                        set_justify: gtk::Justification::Center,
                        set_max_width_chars: 60,
                    }
                },
            }
        }

        let widgets = LyricsWidgets { line_label, button };

        (root, widgets)
    }

    fn bind(&mut self, widgets: &mut LyricsWidgets, _root: &mut gtk::Box) {
        widgets.line_label.set_label(self.line_lyric());
        let handler_id = widgets.button.connect_clicked(glib::clone!(
            #[strong(rename_to=sender)]
            self.sender,
            #[strong(rename_to=position)]
            self.position,
            move |_btn| {
                if let Some(position) = position {
                    sender.input(AppMsg::SeekPositonLyrics(position))
                } else {
                    sender.input(AppMsg::AdwToastBuild("Positon not found".into()))
                }
            }
        ));
        self.signal_handler = Some(handler_id);
    }

    fn unbind(&mut self, widgets: &mut Self::Widgets, _root: &mut Self::Root) {
        if let Some(id) = self.signal_handler.take() {
            widgets.button.disconnect(id)
        }
    }
}
