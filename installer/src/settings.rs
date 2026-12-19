pub mod pages;

use libadwaita::{Application, Window, PreferencesWindow};

pub fn show_settings(app: &Application) {
    let window = PreferencesWindow::builder()
        .application(app)
        .title("Settings - AlppinOS")
        .build();

    app.add_window(&window);
    window.present();
}

pub struct MainWindow {
    window: PreferencesWindow,
}

impl MainWindow {
    pub fn new(app: &Application) -> Self {
        let window = PreferencesWindow::builder()
            .application(app)
            .title("Settings - AlppinOS")
            .build();

        Self { window }
    }

    pub fn present(self) {
        self.window.present();
    }
}