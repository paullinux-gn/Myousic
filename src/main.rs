mod about;
mod app;
mod backend;
mod drag_overlay;
mod init;
mod lyrics_item;
mod menu;
mod shortcuts;
mod track_item;
mod tracklist;

use app::AppModel;
use gtk::prelude::*;
use relm4::{ComponentSender, RelmApp, adw};
use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

use crate::app::AppMsg;

pub static APP_ID: &str = "page.codeberg.M23Snezhok.Vinyl";
pub static OPEN_FILE: Mutex<Option<Vec<PathBuf>>> = Mutex::new(None);
pub static APP_SENDER: OnceLock<ComponentSender<AppModel>> = OnceLock::new();

fn main() {
    gst::init().unwrap();

    let gtk_app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    gtk_app.connect_open(|app, files, _hint| {
        let mut paths: Vec<PathBuf> = vec![];
        for file in files {
            if let Some(path) = file.path()
                && path.exists()
            {
                paths.push(path);
            }
        }
        if !paths.is_empty() {
            if let Some(sender) = APP_SENDER.get() {
                sender.input(AppMsg::OpenResponse(paths, true));
            } else {
                *OPEN_FILE.lock().unwrap() = Some(paths);
            }
        }
        app.activate();
    });

    gtk_app.connect_startup(|_app| {
        set_global_css();
        initialize_custom_icons();
    });

    let relm4_app = RelmApp::from_app(gtk_app);
    relm4_app.run::<AppModel>(());
}

fn initialize_custom_icons() {
    gtk::gio::resources_register_include!("icons.gresource").unwrap();

    let display = gtk::gdk::Display::default().unwrap();
    let theme = gtk::IconTheme::for_display(&display);
    theme.add_resource_path("/page/codeberg/M23Snezhok/Vinyl/icons");
}

fn set_global_css() {
    relm4::set_global_css(
        "
    .song-cover {
        box-shadow: 0px 1px 6px rgba(0,0,0,0.3),
                    0px 2px 12px rgba(0,0,0,0.15),
                    0px 6px 32px rgba(0,0,0,0.1);
        background-color: oklab(from var(--sidebar-bg-color) calc(l - 0.15) a b);
        border-radius: 15px;
        border: none;
        margin: 6px;
    }

    .floating-player {
        background-color: alpha(@window_bg_color, 1.0);
        border-radius: 16px 16px 0 0;
        box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
        transition: background-color 200ms ease-in-out;
    }

    .floating-player:hover {
        background-color: oklab(from var(--sidebar-bg-color) calc(l - 0.05) a b);
    }

    .song-details {
        padding-top: 4px;
        padding-bottom: 4px;
    }

    .song-title {
        font-size: 12pt;
        font-weight: 40;
        font-weight: bold;
    }

    .song-title,
    .song-artist,
    .song-album {
        min-height: 1.5em;
    }

    .transparent-list {
        background-color: transparent;
        box-shadow: none;
    }

    .rounded-image {
        border-radius: 10px;
    }

    .large-title {
        font-weight: bold;
        font-size: 10pt;
    }

    .small-title {
        font-weight: normal;
        font-size: 9pt;
    }

    .overlay-layer {
        opacity: 0;
        background-color: alpha(@accent_bg_color, 0.95);
        transition: opacity 300ms ease-in-out;
    }

    .overlay-layer.visible {
        opacity: 1;
    }

    .track-background {
        background-color: alpha(var(--sidebar-bg-color), 1);
    }
",
    );
}
