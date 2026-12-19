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

        // Clone needed values for the async task
        {
            let app = window.app.clone();
            let plan = window.plan.clone();
            let status_clone = status.clone();
            let finish_btn_clone = finish_btn.clone();

            gtk4::glib::MainContext::default().spawn_local(async move {
                use std::cell::RefCell;
                use std::rc::Rc;

                let progress_val = Rc::new(RefCell::new(0.0f32));
                let status_ref = Rc::new(status_clone);

                // Step 1: Partition
                {
                    status_ref.set_text("Partitioning disk...");
                    if let Err(e) = Self::partition(&plan).await {
                        glib::MainContext::default().spawn_local(clone!(@weak status_ref => move || {
                            status_ref.set_text(&format!("Partition error: {e}"));
                        }));
                        return;
                    }
                }

                // Step 2: Extract
                {
                    status_ref.set_text("Extracting system...");
                    if let Err(e) = Self::extract(&plan).await {
                        glib::MainContext::default().spawn_local(clone!(@weak status_ref => move || {
                            status_ref.set_text(&format!("Extraction error: {e}"));
                        }));
                        return;
                    }
                }

                // Step 3: Configure
                {
                    status_ref.set_text("Configuring system...");
                    if let Err(e) = Self::configure(&plan).await {
                        glib::MainContext::default().spawn_local(clone!(@weak status_ref => move || {
                            status_ref.set_text(&format!("Configure error: {e}"));
                        }));
                        return;
                    }
                }

                // Step 4: Bootloader
                {
                    status_ref.set_text("Installing bootloader...");
                    if let Err(e) = Self::bootloader(&plan).await {
                        glib::MainContext::default().spawn_local(clone!(@weak status_ref => move || {
                            status_ref.set_text(&format!("Bootloader error: {e}"));
                        }));
                        return;
                    }
                }

                // Done
                glib::MainContext::default().spawn_local(clone!(@weak status_ref, finish_btn_clone => move || {
                    status_ref.set_text("Installation complete!");
                    finish_btn_clone.set_sensitive(true);
                }));
            });
        }

        Self { page }
    }

    async fn partition(plan: &super::InstallPlan) -> backend::Result<()> {
        partition::erase_disk(plan).await?;
        Ok(())
    }

    async fn extract(plan: &super::InstallPlan) -> backend::Result<()> {
        // In live session, extract rootfs from ISO squashfs
        if let Some(iso_path) = std::env::var_os("ISO_PATH").as_ref() {
            let iso_path = std::path::Path::new(iso_path);
            let rootfs = iso_path.parent().unwrap_or(std::path::Path::new("/run/live/medium/live"));
            let squashfs = rootfs.join("filesystem.squashfs");
            if squashfs.exists() {
                bootstrap::unsquash_rootfs(&squashfs, std::path::Path::new("/mnt")).await?;
            }
        }
        Ok(())
    }

    async fn configure(plan: &super::InstallPlan) -> backend::Result<()> {
        let target = std::path::Path::new("/mnt");
        let username = &plan.username;
        if !username.is_empty() {
            tokio::fs::create_dir_all(target.join("etc/skel")).await?;
            // Write basic passwd and shadow entries
            let _ = tokio::fs::write(target.join("etc/passwd"), format!("root:x:0:0:root:/root:/bin/bash\n{username}:x:1000:1000::/home/{username}:/bin/bash\n")).await;
        }
        Ok(())
    }

    async fn bootloader(plan: &super::InstallPlan) -> backend::Result<()> {
        let cfg = bootloader::BootloaderConfig::default();
        bootloader::install_grub(std::path::Path::new("/mnt"), &cfg).await?;
        Ok(())
    }

    pub fn into<CabinetPage>(self) -> CabinetPage {
        self.page
    }
}