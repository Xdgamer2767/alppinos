pub mod network;
pub mod bluetooth;
pub mod power;
pub mod display;
pub mod sound;
pub mod privacy;
pub mod appearance;
pub mod keyboard;
pub mod mouse;
pub mod notifications;
pub mod users;
pub mod datetime;
pub mod languages;
pub mod storage;
pub mod updates;

use libadwaita::{Application, Window, PreferencesWindow};

pub fn show_settings(app: &Application) {
    let window = PreferencesWindow::builder()
        .application(app)
        .title("Settings - AlppinOS")
        .build();

    app.add_window(window);
    window.present();
}