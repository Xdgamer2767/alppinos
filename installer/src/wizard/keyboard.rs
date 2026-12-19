use gtk4::prelude::*;
use libadwaita::{Button, CabinetPage, ComboBoxText, Label};

use super::MainWindow;

const LAYOUTS: [(&str, &str); 15] = [
    ("us", "US - English (US)"),
    ("es", "ES - Spanish (Spain)"),
    ("es_nodeadkeys", "ES - Spanish (Latin)"),
    ("fr", "FR - French (France)"),
    ("de", "DE - German (Germany)"),
    ("it", "IT - Italian (Italy)"),
    ("pt", "PT - Portuguese (Brazil)"),
    ("nl", "NL - Dutch (Netherlands)"),
    ("ru", "RU - Russian (Russia)"),
    ("jp", "JP - Japanese (Japan)"),
    ("kr", "KR - Korean (Korea)"),
    ("cn", "CN - Chinese - Simplified"),
    ("us-intl", "US Intl - US International"),
    ("dvorak", "DV - Dvorak"),
    ("colemak", "CM - Colemak"),
];

pub struct KeyboardPage {
    page: CabinetPage,
}

impl KeyboardPage {
    pub fn new(window: &MainWindow) -> Self {
        let title = Label::new(Some("Keyboard Layout"));

        let label = Label::new(Some("Select your keyboard layout:"));

        let combo = ComboBoxText::new();
        for (code, name) in LAYOUTS {
            combo.append(code, name);
        }
        combo.set_active(Some(0));

        let back_btn = Button::builder()
            .label("Back")
            .build();
        back_btn.connect_clicked(clone!(@weak window => move |_| {
            window.switch_page(super::welcome::WelcomePage::new(window));
        }));

        let next_btn = Button::builder()
            .label("Next")
            .css_classes(["btn-primary"])
            .build();
        next_btn.connect_clicked(clone!(@weak window, combo => move |_| {
            if let Some(active_id) = combo.active_id() {
                window.plan.keyboard_layout = active_id;
            }
            window.switch_page(super::partition::PartitionPage::new(window));
        }));

        let page = CabinetPage::new(
            Some(title),
            Some(label),
            &[&combo]);

        page.set_next_button(Some(&next_btn));
        page.set_cancel_button(Some(&back_btn));

        Self { page }
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}