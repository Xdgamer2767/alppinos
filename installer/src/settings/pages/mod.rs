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

use libadwaita::Widget;

// Export all page functions
pub fn network_page() -> Widget { network::create_page() }
pub fn bluetooth_page() -> Widget { bluetooth::create_page() }
pub fn power_page() -> Widget { power::create_page() }
pub fn display_page() -> Widget { display::create_page() }
pub fn sound_page() -> Widget { sound::create_page() }
pub fn privacy_page() -> Widget { privacy::create_page() }
pub fn appearance_page() -> Widget { appearance::create_page() }
pub fn keyboard_page() -> Widget { keyboard::create_page() }
pub fn mouse_page() -> Widget { mouse::create_page() }
pub fn notifications_page() -> Widget { notifications::create_page() }
pub fn users_page() -> Widget { users::create_page() }
pub fn datetime_page() -> Widget { datetime::create_page() }
pub fn languages_page() -> Widget { languages::create_page() }
pub fn storage_page() -> Widget { storage::create_page() }
pub fn updates_page() -> Widget { updates::create_page() }