pub const ACCENT: &str = "#007AFF";
pub const SURFACE: &str = "#1D1D1F";
pub const SURFACE_ELEVATED: &str = "#2C2C2E";
pub const TEXT: &str = "#FFFFFF";
pub const TEXT_SECONDARY: &str = "#EBEBF599";
pub const SEPARATOR: &str = "#38383A";

pub const CSS: &str = r#"
:root {
    --accent: #007AFF;
    --surface: #1D1D1F;
    --surface-elevated: #2C2C2E;
    --text: #FFFFFF;
    --text-secondary: #EBEBF599;
    --separator: #38383A;
}

window {
    background-color: #1D1D1F;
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
    color: #EBEBF599;
    margin-top: 8px;
}

.page-title {
    font-size: 24px;
    font-weight: 600;
    color: #FFFFFF;
}

.page-subtitle {
    font-size: 14px;
    color: #EBEBF599;
    margin-top: 4px;
}

.install-card {
    background-color: rgba(44, 44, 46, 0.8);
    border-radius: 12px;
    border: 1px solid rgba(56, 56, 58, 0.5);
    padding: 20px;
}

.disk-row {
    background-color: rgba(44, 44, 46, 0.6);
    border-radius: 10px;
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
    color: #EBEBF599;
}

.entry-macos {
    background-color: rgba(44, 44, 46, 0.8);
    border-radius: 10px;
    border: 1px solid rgba(56, 56, 58, 0.5);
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
    border-radius: 10px;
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
    color: #EBEBF599;
}

.btn-secondary {
    background-color: transparent;
    color: #007AFF;
    border-radius: 10px;
    padding: 10px 20px;
    font-weight: 500;
    border: none;
}

.btn-secondary:hover {
    background-color: rgba(0, 122, 255, 0.12);
}

.progress-bar {
    background-color: rgba(44, 44, 46, 0.9);
    border-radius: 6px;
}

.log-view {
    font-family: "JetBrains Mono", monospace;
    font-size: 12px;
    background-color: rgba(29, 29, 31, 0.9);
    color: #EBEBF5;
    border-radius: 8px;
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