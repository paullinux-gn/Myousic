// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod about;
mod app;
mod backend;
mod bottom_bar;
mod drag_overlay;
mod i18n;
mod init;
mod lyrics_item;
mod menu;
mod settings;
mod sheet_layout;
mod shortcuts;
mod track_item;
mod tracklist;

use app::AppModel;
use gtk::prelude::*;
use relm4::{ComponentSender, RelmApp, adw};
use std::{
    path::PathBuf,
    sync::{LazyLock, Mutex, OnceLock},
};

use crate::{app::AppMsg, i18n::I18N};

pub static APP_ID: &str = "page.codeberg.M23Snezhok.Vinyl";
pub static OPEN_FILE: Mutex<Option<Vec<PathBuf>>> = Mutex::new(None);
pub static APP_SENDER: OnceLock<ComponentSender<AppModel>> = OnceLock::new();
pub static ATTRIBUTE_HOST_PATH: &str = "xattr::document-portal.host-path";

fn main() {
    gst::init().unwrap();
    LazyLock::force(&I18N);
    LazyLock::force(&i18n::LANGUAGE_LOADER);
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
        relm4::set_global_css(include_str!("./style.css"));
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
