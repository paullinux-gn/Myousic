mod app;
mod audio;
mod open_files;
mod metadata;
mod track_item;

use app::AppModel;
use relm4::RelmApp;

fn main() {
    gst::init().unwrap();
    let app = RelmApp::new("relm4.example.Wip");
    app.run::<AppModel>(());
}
