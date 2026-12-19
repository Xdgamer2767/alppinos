pub mod install;
pub mod keyboard;
pub mod partition;
pub mod summary;
pub mod user;
pub mod welcome;

pub use install::InstallPage;
pub use keyboard::KeyboardPage;
pub use partition::PartitionPage;
pub use summary::SummaryPage;
pub use user::UserPage;
pub use welcome::WelcomePage;

use gtk4::prelude::*;
use libadwaita::Application;

use crate::backend::{InstallPlan, InstallStatus};

#[derive(Clone)]
pub struct MainWindow {
    pub app: Application,
    pub plan: InstallPlan,
    pub status: InstallStatus,
}

impl MainWindow {
    pub fn new(app: &Application) -> Self {
        Self {
            app: app.clone(),
            plan: InstallPlan::default(),
            status: InstallStatus::default(),
        }
    }

    pub fn switch_page(&self, page: impl libadwaita::IntoCabinetPage) {
        if let Some(window) = self.app.active_window() {
            if let Some(cabinet) = window
                .children()
                .find_map(|c| c.downcast_ref::<libadwaita::CabinetPage>().ok())
            {
                cabinet.push_page(&page.into());
            }
        }
    }
}