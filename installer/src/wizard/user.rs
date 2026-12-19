use gtk4::prelude::*;
use libadwaita::{Button, CabinetPage, Entry, Label, PasswordEntry, SwitchButton};

use super::MainWindow;

pub struct UserPage {
    page: CabinetPage,
}

impl UserPage {
    pub fn new(window: &MainWindow) -> Self {
        let title = Label::new(Some("Create User Account"));

        let user_label = Label::new(Some("Username:"));
        let user_entry = Entry::new();
        user_entry.set_placeholder_text(Some("alppinos"));

        let name_label = Label::new(Some("Full name:"));
        let name_entry = Entry::new();
        name_entry.set_placeholder_text(Some("AlppinOS User"));

        let pass_label = Label::new(Some("Password:"));
        let pass_entry = PasswordEntry::new();
        pass_entry.set_placeholder_text(Some("••••••••"));

        let auto_label = Label::new(Some("Enable auto-login?"));
        let auto_switch = SwitchButton::new();

        let back_btn = Button::builder()
            .label("Back")
            .build();
        back_btn.connect_clicked(clone!(@weak window => move |_| {
            window.switch_page(super::keyboard::KeyboardPage::new(window));
        }));

        let next_btn = Button::builder()
            .label("Next")
            .css_classes(["btn-primary"])
            .build();
        next_btn.connect_clicked(clone!(@weak window, user_entry, name_entry, pass_entry, auto_switch => move |_| {
            window.plan.username = user_entry.text().to_string();
            window.plan.realname = name_entry.text().to_string();
            window.plan.password = pass_entry.text().to_string();
            window.plan.auto_login = auto_switch.active();
            window.switch_page(super::summary::SummaryPage::new(window));
        }));

        let page = CabinetPage::new(
            Some(title),
            Some(&Label::new(Some("Create your user account"))),
            &[
                &user_label, &user_entry,
                &name_label, &name_entry,
                &pass_label, &pass_entry,
                &auto_label, &auto_switch,
            ]);

        page.set_next_button(Some(&next_btn));
        page.set_cancel_button(Some(&back_btn));

        Self { page }
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}