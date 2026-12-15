use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, TemplateChild};

mod imp {
    use super::*;
    use glib::subclass::InitializingObject;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/org/alppin/settings/appearance.ui")]
    pub struct SettingsAppearance {
        #[template_child]
        pub theme_combo: TemplateChild<gtk::ComboBoxText>,
        #[template_child]
        pub dark_mode_switch: TemplateChild<gtk::Switch>,
        #[template_child]
        pub accent_combo: TemplateChild<gtk::ComboBoxText>,
        #[template_child]
        pub icon_theme_combo: TemplateChild<gtk::ComboBoxText>,
        #[template_child]
        pub cursor_theme_combo: TemplateChild<gtk::ComboBoxText>,
        #[template_child]
        pub font_button: TemplateChild<gtk::FontButton>,
        #[template_child]
        pub scaling_spin: TemplateChild<gtk::SpinButton>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SettingsAppearance {
        const NAME: &'static str = "SettingsAppearance";
        type Type = super::SettingsAppearance;
        type ParentType = adw::PreferencesPage;
    }

    impl ObjectImpl for SettingsAppearance {}
    impl WidgetImpl for SettingsAppearance {}
    impl PreferencesPageImpl for SettingsAppearance {}
}

glib::wrapper! {
    pub struct SettingsAppearance(ObjectSubclass<imp::SettingsAppearance>)
        @extends adw::PreferencesPage, gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SettingsAppearance {
    pub fn new() -> Self {
        glib::Object::new()
    }
}