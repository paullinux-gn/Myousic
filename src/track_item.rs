use crate::AppModel;
use crate::app::AppMsg;
use gtk::GestureClick;
use gtk::gdk::Texture;
use gtk::gio;
use gtk::prelude::*;
use relm4::{gtk::glib, prelude::*, typed_view::grid::RelmGridItem};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct TrackItem {
    pub path: PathBuf,
    pub artist: String,
    pub album: String,
    pub title: String,
    pub duration: String,
    pub texture: Option<Texture>,
    pub sender: ComponentSender<AppModel>,
}

#[derive(Debug)]
pub struct TrackWidgets {
    button: gtk::Button,
    title_label: gtk::Label,
    artist_label: gtk::Label,
    duration_label: gtk::Label,
    image: gtk::Image,
    grid_item: gtk::ListItem,
    popover: gtk::Popover,
    menu_box: gtk::Box,
    play_next: gtk::Button,
}

impl RelmGridItem for TrackItem {
    type Root = gtk::Box;
    type Widgets = TrackWidgets;

    fn setup(item: &gtk::ListItem) -> (gtk::Box, TrackWidgets) {
        relm4::view! {
            root = gtk::Box {
                #[name = "button"]
                gtk::Button {
                    add_css_class: "track-button",
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        #[name = "image"]
                        append = &gtk::Image {
                            add_css_class: "rounded-image",
                            set_overflow: gtk::Overflow::Hidden,
                            set_margin_end: 15,
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_margin_top: 5,
                            set_width_request: 200,

                            #[name = "title_label"]
                            gtk::Label {
                                add_css_class: "large-title",
                                set_halign: gtk::Align::Start,
                                set_ellipsize: gtk::pango::EllipsizeMode::End,
                            },

                            #[name = "artist_label"]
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
                        #[name = "duration_label"]
                        gtk::Label {
                            set_halign: gtk::Align::End,
                            set_margin_end: 7,
                        }
                    },
                },
                #[name = "popover"]
                gtk::Popover {
                    set_has_arrow: false,
                    #[name = "menu_box"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        #[name = "play_next"]
                        gtk::Button {
                            set_halign: gtk::Align::Fill,
                            gtk::Label {
                                set_label: "Play Next",
                                add_css_class: "small-title"
                            },
                            add_css_class: "flat"
                        },
                    }
                }
            }
        }

        let provider = gtk::CssProvider::new();

        let path = std::env::current_dir().unwrap().join("src/styles.css");

        provider.load_from_file(&gio::File::for_path(path));

        if let Some(display) = gtk::gdk::Display::default() {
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
            grid_item: item.clone(),
            popover,
            menu_box,
            play_next,
        };

        (root, widgets)
    }

    fn bind(&mut self, widgets: &mut TrackWidgets, _root: &mut gtk::Box) {
        widgets.title_label.set_label(&self.title.clone());
        widgets.artist_label.set_label(&self.artist.clone());
        widgets.duration_label.set_label(&self.duration.clone());

        if let Some(texture) = &self.texture {
            widgets.image.set_paintable(Some(texture));
            widgets.image.set_overflow(gtk::Overflow::Hidden);
        } else {
            widgets
                .image
                .set_icon_name(Some("audio-x-generic-symbolic"));
        }
        widgets.image.set_pixel_size(40);

        let index = widgets.grid_item.position() as usize;
        widgets.button.connect_clicked(glib::clone!(
            #[strong(rename_to = sender)]
            self.sender,
            #[strong(rename_to = track_item)]
            self,
            move |_btn| {
                // Use the cloned sender to send a message
                sender.input(AppMsg::TrackSelected(track_item.clone(), index))
            }
        ));

        widgets.play_next.connect_clicked(glib::clone!(
            #[strong(rename_to = sender)]
            self.sender,
            #[weak(rename_to = popover)]
            widgets.popover,
            #[strong(rename_to = track_item)]
            self,
            move |_btn| {
                // Use the cloned sender to send a message
                sender.input(AppMsg::PlayNext(track_item.clone()));
                // Use the cloned popover to set a false visible
                popover.set_visible(false);
            }
        ));

        let gesture = GestureClick::new();
        gesture.set_button(gtk::gdk::BUTTON_SECONDARY);
        widgets.button.add_controller(gesture.clone());
        gesture.connect_pressed(glib::clone!(
            #[weak(rename_to = popover)]
            widgets.popover,
            #[weak(rename_to = menu_box)]
            widgets.menu_box,
            move |_, _, x, y| {
                popover.set_child(Some(&menu_box));
                popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                popover.popup();
            }
        ));
    }
}
