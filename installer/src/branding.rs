pub const ACCENT: &str = "#007AFF";
pub const SURFACE: &str = "#1A1A2E";
pub const SURFACE_ELEVATED: &str = "#16213E";
pub const TEXT: &str = "#FFFFFF";
pub const TEXT_SECONDARY: &str = "#DCDCE699";
pub const SEPARATOR: &str = "#3A3A4A";

pub const CSS: &str = r#"
:root {
    --accent: #007AFF;
    --surface: #1A1A2E;
    --surface-elevated: #16213E;
    --text: #FFFFFF;
    --text-secondary: #DCDCE699;
    --separator: #3A3A4A;
}

window {
    background-color: #1A1A2E;
    color: #FFFFFF;
}

.welcome-title {
    font-size: 32px;
    font-weight: 700;
    letter-spacing: -0.5px;
    color: #FFFFFF;
}

.welcome-subtitle {
    font-size: 16px;
    font-weight: 400;
    color: #DCDCE699;
    margin-top: 8px;
}

.page-title {
    font-size: 24px;
    font-weight: 600;
    color: #FFFFFF;
}

.page-subtitle {
    font-size: 14px;
    color: #DCDCE699;
    margin-top: 4px;
}

.install-card {
    background-color: rgba(22, 33, 62, 0.8);
    border-radius: 16px;
    border: 1px solid rgba(58, 58, 74, 0.5);
    padding: 20px;
}

.disk-row {
    background-color: rgba(22, 33, 62, 0.6);
    border-radius: 16px;
    border: 2px solid transparent;
    padding: 16px;
    margin: 4px 0;
}

.disk-row:selected {
    border-color: #007AFF;
    background-color: rgba(0, 122, 255, 0.15);
}

.disk-name {
    font-size: 16px;
    font-weight: 600;
    color: #FFFFFF;
}

.disk-details {
    font-size: 13px;
    color: #DCDCE699;
}

.entry-macos {
    background-color: rgba(22, 33, 62, 0.8);
    border-radius: 16px;
    border: 1px solid rgba(58, 58, 74, 0.5);
    padding: 12px 16px;
    color: #FFFFFF;
    caret-color: #007AFF;
}

.entry-macos:focus {
    border-color: #007AFF;
    box-shadow: 0 0 0 3px rgba(0, 122, 255, 0.25);
}

.btn-primary {
    background-color: #007AFF;
    color: #FFFFFF;
    border-radius: 16px;
    padding: 10px 28px;
    font-weight: 600;
    font-size: 14px;
    border: none;
}

.btn-primary:hover {
    background-color: #0A84FF;
}

.btn-primary:disabled {
    background-color: #2C2C2E;
    color: #DCDCE699;
}

.btn-secondary {
    background-color: transparent;
    color: #007AFF;
    border-radius: 16px;
    padding: 10px 20px;
    font-weight: 500;
    border: none;
}

.btn-secondary:hover {
    background-color: rgba(0, 122, 255, 0.12);
}

.progress-bar {
    background-color: rgba(22, 33, 62, 0.9);
    border-radius: 6px;
}

.log-view {
    font-family: "JetBrains Mono", monospace;
    font-size: 12px;
    background-color: rgba(26, 26, 46, 0.9);
    color: #FFFFFF;
    border-radius: 12px;
    padding: 12px;
}

.label-warning {
    color: #FF9F0A;
    font-weight: 500;
}

C"#;

pub fn load_css() {
    #[cfg(not(target_os = "windows"))]
    {
        use gtk4::prelude::*;
        let provider = gtk4::CssProvider::new();
        if let Ok(_) = provider.load_from_string(CSS) {
            if let Some(display) = gdk4::Display::default() {
                gtk4::style_context_add_provider_for_display(
                    &display,
                    &provider,
                    gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }
        }
    }
}