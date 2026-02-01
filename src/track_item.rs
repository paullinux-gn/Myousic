use crate::AppModel;
use crate::app::AppMsg;
use crate::audio::track_info::TrackInfo;
use crate::cover::make_texture;

use gtk::gdk::Display;
use gtk::glib::SignalHandlerId;
use gtk::prelude::*;
use relm4::{gtk::glib, prelude::*, typed_view::grid::RelmGridItem};
use std::sync::Arc;

#[derive(Debug)]
pub struct TrackItem {
    info: Arc<TrackInfo>,
    sender: ComponentSender<AppModel>,
    signal_handler: Option<SignalHandlerId>,
}

impl TrackItem {
    pub fn new(sender: ComponentSender<AppModel>, info: Arc<TrackInfo>) -> Self {
        TrackItem {
            info,
            sender,
            signal_handler: Default::default(),
        }
    }
}

#[derive(Debug)]
pub struct TrackWidgets {
    button: gtk::Button,
    title_label: gtk::Label,
    artist_label: gtk::Label,
    duration_label: gtk::Label,
    image: gtk::Image,
    grid_item: gtk::ListItem,
}

impl RelmGridItem for TrackItem {
    type Root = gtk::Box;
    type Widgets = TrackWidgets;

    fn setup(item: &gtk::ListItem) -> (gtk::Box, TrackWidgets) {
        relm4::view! {
            item.set_activatable(false),
            item.set_focusable(false),
            root = gtk::Box {
                #[name(button)]
                gtk::Button {
                    add_css_class: "flat",
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        #[name(image)]
                        append = &gtk::Image {
                            add_css_class: "rounded-image",
                            set_overflow: gtk::Overflow::Hidden,
                            set_margin_end: 15,
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_margin_top: 5,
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
                            set_halign: gtk::Align::End,
                            set_margin_end: 7,
                        }
                    },
                },
            }
        }

        let provider = gtk::CssProvider::new();

        provider.load_from_string(include_str!("styles.css"));

        if let Some(display) = Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let widgets = TrackWidgets {
            button,
            title_label,
            artist_label,
            duration_label,
            image,
            grid_item: glib::clone!(
                #[strong]
                item,
                move || item
            )(),
        };

        (root, widgets)
    }

    fn bind(&mut self, widgets: &mut TrackWidgets, _root: &mut gtk::Box) {
        widgets.title_label.set_label(self.info.title());
        widgets.artist_label.set_label(self.info.artist());
        let duration = format!(
            "{:02}:{:02}",
            &self.info.duration() / 60,
            &self.info.duration() % 60
        );
        widgets.duration_label.set_label(&duration);

        // FIXME: Too much CPU/RAM usage when there are a large number of objects
        // TODO: Need implement cache
        let (sender_async_channel, receiver) = async_channel::bounded(1);

        glib::clone!(
            #[strong(rename_to = path)]
            self.info.path(),
            #[strong]
            sender_async_channel,
            move || {
                relm4::spawn_blocking(move || {
                    let texture = make_texture(&path);

                    sender_async_channel.send_blocking(texture).unwrap();
                });
            }
        )();

        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = image)]
            widgets.image,
            async move {
                if let Ok(texture) = receiver.recv().await {
                    if let Some(texture) = texture {
                        image.set_paintable(Some(&texture));
                        image.set_overflow(gtk::Overflow::Hidden);
                    } else {
                        image.set_icon_name(Some("audio-x-generic-symbolic"));
                    }
                    image.set_pixel_size(40);
                }
            }
        ));

        let index = widgets.grid_item.position() as usize;
        let handler_id = widgets.button.connect_clicked(glib::clone!(
            #[strong(rename_to = sender)]
            self.sender,
            move |_btn| {
                // Use the cloned sender to send a message
                sender.input(AppMsg::TrackSelected(index))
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
