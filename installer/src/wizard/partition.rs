use gtk4::prelude::*;
use libadwaita::{Button, CabinetPage, Label, ListBox, ListBoxRow};

use super::MainWindow;
use crate::backend::partition::{Disk, list_disks, PartitionScheme};

pub struct PartitionPage {
    page: CabinetPage,
}

impl PartitionPage {
    pub fn new(window: &MainWindow) -> Self {
        let title = Label::new(Some("Disk Partitioning"));
        let subtitle = Label::new(Some("Select how to partition your disk"));

        let disk_list = ListBox::new();
        disk_list.set_selection_mode(libadwaita::SelectionMode::single());

        // Populate disks
        if let Ok(disks) = futures::executor::block_on(list_disks()) {
            for disk in disks {
                let row: ListBoxRow = Self::make_disk_row(&disk);
                let disk_name = disk.name.clone();
                disk_list.append(&row);
                row.connect_activate(clone!(@weak window, disk_name => move |_| {
                    window.plan.target_disk = disk_name.clone();
                    window.plan.scheme = PartitionScheme::EraseDisk;
                    window.switch_page(super::install::InstallPage::new(window));
                }));
            }
        }

        let back_btn = Button::builder()
            .label("Back")
            .build();
        back_btn.connect_clicked(clone!(@weak window => move |_| {
            window.switch_page(super::user::UserPage::new(window));
        }));

        let next_btn = Button::builder()
            .label("Next")
            .css_classes(["btn-primary"])
            .build();
        next_btn.connect_clicked(clone!(@weak window => move |_| {
            window.switch_page(super::install::InstallPage::new(window));
        }));

        let page = CabinetPage::new(
            Some(title),
            Some(subtitle),
            &[&disk_list]);

        page.set_next_button(Some(&next_btn));
        page.set_cancel_button(Some(&back_btn));

        Self { page }
    }

    fn make_disk_row(disk: &Disk) -> ListBoxRow {
        let name = Label::new(Some(&disk.name));
        ListBoxRow::builder()
            .activate_on_click(true)
            .child(&name)
            .build()
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}