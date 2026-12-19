use gtk4::prelude::*;
use libadwaita::{Button, CabinetPage, Label};

use super::MainWindow;

pub struct SummaryPage {
    page: CabinetPage,
}

impl SummaryPage {
    pub fn new(window: &MainWindow) -> Self {
        let title = Label::new(Some("Installation Summary"));

        let target = Label::new(Some(&format!("Target disk: {}", window.plan.target_disk)));
        let layout = Label::new(Some(&format!(
            "Keyboard: {}\nUsername: {}\nReal name: {}",
            window.plan.keyboard_layout,
            window.plan.username,
            window.plan.realname
        )));

        let warning = Label::new(Some("WARNING: This will erase all data on the selected disk!"));
        warning.add_css_class("label-warning");

        let back_btn = Button::builder()
            .label("Back")
            .build();
        back_btn.connect_clicked(clone!(@weak window => move |_| {
            window.switch_page(super::user::UserPage::new(window));
        }));

        let install_btn = Button::builder()
            .label("Install")
            .css_classes(["btn-primary", "destructive-warning"])
            .build();
        install_btn.connect_clicked(clone!(@weak window => move |_| {
            window.status.in_progress = true;
            window.switch_page(super::install::InstallPage::new(window));
        }));

        let page = CabinetPage::new(
            Some(title),
            Some(&warning),
            &[&target, &layout]);

        page.set_next_button(Some(&install_btn));
        page.set_cancel_button(Some(&back_btn));

        Self { page }
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}