mod app;
mod audio;
mod cover;
mod lyrics_item;
mod open_files;
mod track_item;

use app::AppModel;
use gtk::{
    gio::prelude::{ActionMapExtManual, ApplicationExt},
    prelude::GtkApplicationExt,
};
use relm4::RelmApp;

fn main() {
    gst::init().unwrap();
    let app = RelmApp::new("page.codeberg.M23Snezhok.Vinyl");
    set_global_css();
    let gtk_app = relm4::main_application();
    #[rustfmt::skip] // because rustfmt would make this code piece messy
    gtk_app.add_action_entries([
        gtk::gio::ActionEntry::builder("quit")
        .activate(|app: &gtk::Application, _, _| {
            app.quit();
        })
        .build(),
    ]);
    gtk_app.set_accels_for_action("app.quit", &["<primary>q"]);
    app.run::<AppModel>(());
}

fn set_global_css() {
    relm4::set_global_css(
        "
    .song-cover {
        border-radius: 15px;
        border: none;
        margin: 6px;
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
",
    );
}
