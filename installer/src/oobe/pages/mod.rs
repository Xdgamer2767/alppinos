pub mod welcome;
pub mod language;
pub mod timezone;
pub mod keyboard;
pub mod wifi;
pub mod user;
pub mod privacy;
pub mod summary;

use libadwaita::Widget;

// Export all page functions
pub fn welcome_page() -> Widget { welcome::create_page() }
pub fn language_page() -> Widget { language::create_page() }
pub fn timezone_page() -> Widget { timezone::create_page() }
pub fn keyboard_page() -> Widget { keyboard::create_page() }
pub fn wifi_page() -> Widget { wifi::create_page() }
pub fn user_page() -> Widget { user::create_page() }
pub fn privacy_page() -> Widget { privacy::create_page() }
pub fn summary_page() -> Widget { summary::create_page() }