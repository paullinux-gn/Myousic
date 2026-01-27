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
