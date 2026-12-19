use gtk4::prelude::*;
use libadwaita::{Button, CabinetPage, Label};

use super::MainWindow;

pub struct WelcomePage {
    page: CabinetPage,
}

impl WelcomePage {
    pub fn new(window: &MainWindow) -> Self {
        let title = Label::new(Some("Welcome to AlppinOS"));
        title.add_css_class("welcome-title");

        let subtitle = Label::new(Some("Let's set up your system"));
        subtitle.add_css_class("welcome-subtitle");

        let next_btn = Button::builder()
            .label("Next")
            .css_classes(["btn-primary"])
            .build();
        next_btn.connect_clicked(clone!(@weak window => move |_| {
            window.switch_page(super::keyboard::KeyboardPage::new(window));
        }));

        let page = CabinetPage::new(
            Some(title),
            Some(subtitle),
            &[]);

        page.set_next_button(Some(&next_btn));
        Self { page }
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}