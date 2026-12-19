pub mod pages;
pub mod ipc;

use libadwaita::{Application, Window, PreferencesWindow};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct Settings {
    pub network: NetworkSettings,
    pub bluetooth: BluetoothSettings,
    pub power: PowerSettings,
    pub display: DisplaySettings,
    pub sound: SoundSettings,
    pub privacy: PrivacySettings,
    pub appearance: AppearanceSettings,
    pub keyboard: KeyboardSettings,
    pub mouse: MouseSettings,
    pub notifications: NotificationSettings,
    pub users: UserSettings,
    pub date_time: DateTimeSettings,
    pub languages: LanguagesSettings,
    pub storage: StorageSettings,
    pub updates: UpdatesSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            network: NetworkSettings::default(),
            bluetooth: BluetoothSettings::default(),
            power: PowerSettings::default(),
            display: DisplaySettings::default(),
            sound: SoundSettings::default(),
            privacy: PrivacySettings::default(),
            appearance: AppearanceSettings::default(),
            keyboard: KeyboardSettings::default(),
            mouse: MouseSettings::default(),
            notifications: NotificationSettings::default(),
            users: UserSettings::default(),
            date_time: DateTimeSettings::default(),
            languages: LanguagesSettings::default(),
            storage: StorageSettings::default(),
            updates: UpdatesSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct NetworkSettings {
    pub wifi_enabled: bool,
    pub airplane_mode: bool,
    pub proxy_enabled: bool,
    pub proxy_address: String,
    pub proxy_port: u16,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothSettings {
    pub enabled: bool,
    pub discoverable: bool,
    pub visibility_timeout: u32,
}

#[derive(Debug, Clone, Default)]
pub struct PowerSettings {
    pub suspend_on_lid: bool,
    pub auto_suspend: bool,
    pub suspend_timeout: u32,
    pub dim_timeout: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DisplaySettings {
    pub night_light: bool,
    pub night_light_temperature: u32,
    pub night_light_location: NightLightLocation,
}

#[derive(Debug, Clone)]
pub enum NightLightLocation {
    Automatic,
    Manual,
}

impl Default for NightLightLocation {
    fn default() -> Self {
        Self::Automatic
    }
}

#[derive(Debug, Clone, Default)]
pub struct SoundSettings {
    pub volume: u8,
    pub muted: bool,
    pub allow_volume_up_down: bool,
    pub max_volume_step: u8,
}

#[derive(Debug, Clone, Default)]
pub struct PrivacySettings {
    pub screen_recording: bool,
    pub microphone_recording: bool,
    pub location_services: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AppearanceSettings {
    pub theme: String,
    pub icon_theme: String,
    pub cursor_theme: String,
    pub font_family: String,
    pub font_size: u8,
    pub show_battery_percentage: bool,
    pub animate_windows: bool,
}

#[derive(Debug, Clone, Default)]
pub struct KeyboardSettings {
    pub layout: String,
    pub variant: String,
    pub options: Vec<String>,
    pub ctrl_modifier: CtrlModifier,
}

#[derive(Debug, Clone)]
pub enum CtrlModifier {
    Natural,
    Emacs,
}

impl Default for CtrlModifier {
    fn default() -> Self {
        Self::Natural
    }
}

#[derive(Debug, Clone, Default)]
pub struct MouseSettings {
    pub natural_scroll: bool,
    pub accel_speed: i8,
    pub left_handed: bool,
    pub double_click_time: u32,
}

#[derive(Debug, Clone, Default)]
pub struct NotificationSettings {
    pub enabled: bool,
    pub do_not_disturb: bool,
    pub show_on_lockscreen: bool,
    pub importance_level: ImportanceLevel,
}

#[derive(Debug, Clone)]
pub enum ImportanceLevel {
    Off,
    Minimal,
    Low,
    Normal,
    High,
}

impl Default for ImportanceLevel {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Default)]
pub struct UserSettings {
    pub auto_login: bool,
    pub lock_screen_on_suspend: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DateTimeSettings {
    pub timezone: String,
    pub format_24h: bool,
    pub show_seconds: bool,
    pub ntp_sync: bool,
}

#[derive(Debug, Clone, Default)]
pub struct LanguagesSettings {
    pub language: String,
    pub formats: String,
}

#[derive(Debug, Clone, Default)]
pub struct StorageSettings {
    pub mount_removable_media: bool,
    pub keep_cache: u64,
}

#[derive(Debug, Clone, Default)]
pub struct UpdatesSettings {
    pub auto_update: bool,
    pub notify_on_install: bool,
    pub check_for_updates: bool,
}

pub struct SettingsPage {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub widget: fn(&Settings) -> libadwaita::Widget,
}

pub fn get_settings_pages() -> Vec<SettingsPage> {
    vec![
        SettingsPage { id: "network", title: "Network", icon: "network-workgroup", widget: pages::network::create_page },
        SettingsPage { id: "bluetooth", title: "Bluetooth", icon: "bluetooth", widget: pages::bluetooth::create_page },
        SettingsPage { id: "power", title: "Power", icon: "power-management", widget: pages::power::create_page },
        SettingsPage { id: "display", title: "Display", icon: "preferences-display", widget: pages::display::create_page },
        SettingsPage { id: "sound", title: "Sound", icon: "audio-volume-high", widget: pages::sound::create_page },
        SettingsPage { id: "privacy", title: "Privacy", icon: "preferences-system", widget: pages::privacy::create_page },
        SettingsPage { id: "appearance", title: "Appearance", icon: "preferences-desktop-theme", widget: pages::appearance::create_page },
        SettingsPage { id: "keyboard", title: "Keyboard", icon: "input-keyboard", widget: pages::keyboard::create_page },
        SettingsPage { id: "mouse", title: "Mouse & Touchpad", icon: "input-tablet", widget: pages::mouse::create_page },
        SettingsPage { id: "notifications", title: "Notifications", icon: "notifications", widget: pages::notifications::create_page },
        SettingsPage { id: "users", title: "Users", icon: "system-users", widget: pages::users::create_page },
        SettingsPage { id: "datetime", title: "Date & Time", icon: "clock", widget: pages::datetime::create_page },
        SettingsPage { id: "languages", title: "Languages", icon: "applications-internet", widget: pages::languages::create_page },
        SettingsPage { id: "storage", title: "Storage", icon: "drive-harddisk", widget: pages::storage::create_page },
        SettingsPage { id: "updates", title: "Updates", icon: "view-refresh", widget: pages::updates::create_page },
    ]
}