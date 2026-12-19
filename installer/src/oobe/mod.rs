pub mod pages;

use libadwaita::{Application, Window, PreferencesWindow};

pub fn show_oobe(app: &Application) {
    let window = PreferencesWindow::builder()
        .application(app)
        .title("AlppinOS Setup Assistant")
        .build();

    app.add_window(&window);
    window.present();
}

pub struct OobeWindow {
    window: PreferencesWindow,
    current_page: usize,
}

impl OobeWindow {
    pub fn new(app: &Application) -> Self {
        let window = PreferencesWindow::builder()
            .application(app)
            .title("AlppinOS Setup Assistant")
            .build();

        Self { window, current_page: 0 }
    }

    pub fn present(self) {
        self.window.present();
    }
}