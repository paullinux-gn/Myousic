use crate::AppModel;

use gtk::prelude::*;
use relm4::{prelude::*, typed_view::list::RelmListItem};

//FINISHME: Add sync lyric
#[derive(Debug)]
pub struct LyricsItem {
    position: Option<f64>,
    line_lyric: String,
    sender: ComponentSender<AppModel>,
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
        }
    }

    pub fn line_lyric(&self) -> &str {
        &self.line_lyric
    }
}

#[derive(Debug)]
pub struct LyricsWidgets {
    line_label: gtk::Label,
}

impl RelmListItem for LyricsItem {
    type Root = gtk::Box;
    type Widgets = LyricsWidgets;

    fn setup(item: &gtk::ListItem) -> (gtk::Box, LyricsWidgets) {
        relm4::view! {
            item.set_activatable(false),
            item.set_focusable(false),
            root = gtk::Box {
                set_size_request: (340, 60),
                set_hexpand: true,
                #[name(button)]
                gtk::Button {
                    set_width_request: 340,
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

        let widgets = LyricsWidgets { line_label };

        (root, widgets)
    }

    fn bind(&mut self, widgets: &mut LyricsWidgets, _root: &mut gtk::Box) {
        widgets.line_label.set_label(self.line_lyric());
    }
}
