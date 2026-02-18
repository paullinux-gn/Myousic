mod about;
mod app;
mod audio;
mod cover;
mod lyrics_item;
mod track_item;

use app::AppModel;
use relm4::RelmApp;

pub static APP_ID: &str = "page.codeberg.M23Snezhok.Vinyl";

fn main() {
    gst::init().unwrap();
    let app = RelmApp::new(APP_ID);
    set_global_css();
    initialize_custom_icons();
    app.run::<AppModel>(());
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
