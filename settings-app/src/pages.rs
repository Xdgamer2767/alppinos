use adw::subclass::prelude::*;
use gtk::prelude::*;

pub fn initialize(navigator: &adw::NavigationView) {
    // Appearance page
    let appearance = SettingsAppearance::new();
    navigator.append(Some(&appearance));

    // Wallpaper page
    let wallpaper = SettingsWallpaper::new();
    navigator.append(Some(&wallpaper));

    // Hyprland page
    let hyprland = SettingsHyprland::new();
    navigator.append(Some(&hyprland));

    // AGS page
    let ags = SettingsAGS::new();
    navigator.append(Some(&ags));

    // Waybar page
    let waybar = SettingsWaybar::new();
    navigator.append(Some(&waybar));

    // Keyboard page
    let keyboard = SettingsKeyboard::new();
    navigator.append(Some(&keyboard));

    // Display page
    let display = SettingsDisplay::new();
    navigator.append(Some(&display));

    // Lock screen page
    let lockscreen = SettingsLockscreen::new();
    navigator.append(Some(&lockscreen));

    // Audio page
    let audio = SettingsAudio::new();
    navigator.append(Some(&audio));

    // Network page
    let network = SettingsNetwork::new();
    navigator.append(Some(&network));

    // Bluetooth page
    let bluetooth = SettingsBluetooth::new();
    navigator.append(Some(&bluetooth));

    // Power page
    let power = SettingsPower::new();
    navigator.append(Some(&power));

    // Users page
    let users = SettingsUsers::new();
    navigator.append(Some(&users));

    // Apps page
    let apps = SettingsApps::new();
    navigator.append(Some(&apps));

    // Startup page
    let startup = SettingsStartup::new();
    navigator.append(Some(&startup));

    // Updates page
    let updates = SettingsUpdates::new();
    navigator.append(Some(&updates));

    // About page
    let about = SettingsAbout::new();
    navigator.append(Some(&about));
}