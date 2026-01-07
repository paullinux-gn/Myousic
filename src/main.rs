mod app;
mod audio;
mod metadata;
mod open_files;
mod track_item;

use app::AppModel;
use relm4::RelmApp;

fn main() {
    gst::init().unwrap();
    let app = RelmApp::new("page.codeberg.M23Snezhok.Vinyl");
    app.run::<AppModel>(());
}
