pub mod backend;
pub mod branding;
pub mod installer;
pub mod settings;
pub mod wizard;

use libadwaita::Application;

fn main() -> glib::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let app = Application::builder()
        .application_id("org.alppinos.Installer")
        .build();

    app.connect_activate(|app| {
        branding::load_css();
        // Check if opening settings (from command line or default installer)
        if std::env::args().any(|arg| arg == "--settings") {
            settings::MainWindow::new(app).present();
        } else {
            wizard::MainWindow::new(app).present();
        }
    });

    app.run()
}