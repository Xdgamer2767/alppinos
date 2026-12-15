use adw::subclass::prelude::*;
use gtk::prelude::*;

mod pages;

#[default]
pub struct MainWindow {
    pub navigator: adw::NavigationView,
}

impl Default for MainWindow {
    fn default() -> Self {
        Self {
            navigator: adw::NavigationView::new(),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for MainWindow {
    const NAME: &'static str = "AlppinSettingsWindow";
    type Type = super::MainWindow;
    type Interfaces = [adw::ApplicationWindowImpl];
}

impl ObjectImpl for MainWindow {
    fn constructed(&self) {
        // Initialize the window
        let obj = self.obj();
        obj.setup();
    }
}

impl WidgetImpl for MainWindow {
    fn setup(&self) {
        // Set window properties
        self.navigator.set_vexpand(true);
        self.navigator.set_vexpand_set(true);

        // Set application menu
        let app = adw::Application::get_default();
        if let Some(app) = app {
            // About window action
            let about_action = gtk::ActionEntry::new(
                Some("about"),
                None,
                None,
                None,
                None,
                None,
            );
            app.add_action_entries(&[
                // We'll use the built-in about support
            ]);
        }

        // Add navigator to window
        self.set_child(Some(&self.navigator));

        // Initialize all settings pages
        pages::initialize(&self.navigator);
    }
}

impl MainWindow {
    pub fn new() -> Self {
        Self::default()
    }
}