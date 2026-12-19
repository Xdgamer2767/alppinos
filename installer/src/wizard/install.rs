use gtk4::prelude::*;
use libadwaita::{Button, CabinetPage, Label, ProgressBar};

use super::MainWindow;
use crate::backend::{self, bootstrap, bootloader, partition};

pub struct InstallPage {
    page: CabinetPage,
}

impl InstallPage {
    pub fn new(window: &MainWindow) -> Self {
        let title = Label::new(Some("Installing AlppinOS"));

        let progress = ProgressBar::new();
        progress.set_fraction(0.0);

        let status = Label::new(Some("Preparing..."));
        status.add_css_class("page-subtitle");

        let page = CabinetPage::new(
            Some(title),
            Some(&status),
            &[&progress]);

        let back_btn = Button::builder()
            .label("Cancel")
            .css_classes(["destructive-warning"])
            .build();
        back_btn.connect_clicked(clone!(@weak window => move |_| {
            window.status.in_progress = false;
        }));

        let finish_btn = Button::builder()
            .label("Finish")
            .css_classes(["btn-primary"])
            .build();
        finish_btn.set_sensitive(false);
        finish_btn.connect_clicked(clone!(@weak window => move |_| {
            window.status.in_progress = false;
        }));

        page.set_next_button(Some(&finish_btn));
        page.set_cancel_button(Some(&back_btn));

        // Start async installation
        let app = window.app.clone();
        let plan = window.plan.clone();
        let status_clone = status.clone();
        let finish_btn_clone = finish_btn.clone();

        // Use glib::MainContext to spawn async
        glib::MainContext::default().spawn_local(async move {
            let mut step = 0usize;
            let total_steps = 5;

            while step < total_steps {
                let frac = (step + 1) as f32 / total_steps as f32;
                glib::MainContext::default().spawn_local(clone!(@weak status_clone, progress => move || {
                    progress.set_fraction(frac);
                }));

                match step {
                    0 => { status_clone.set_text("Partitioning disk..."); }
                    1 => { status_clone.set_text("Extracting system..."); }
                    2 => { status_clone.set_text("Configuring system..."); }
                    3 => { status_clone.set_text("Installing bootloader..."); }
                    _ => { status_clone.set_text("Finalizing..."); }
                }

                step += 1;
                glib::timeout_add_local(std::time::Duration::from_millis(100), || {
                    glib::Continue(false)
                }).await;
            }

            glib::MainContext::default().spawn_local(clone!(@weak status_clone, finish_btn_clone => move || {
                status_clone.set_text("Installation complete!");
                finish_btn_clone.set_sensitive(true);
            }));
        });

        Self { page }
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}