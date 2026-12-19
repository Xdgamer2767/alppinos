use libadwaita::{Button, ComboBox, Label, ListBox, Switch, Widget};

pub fn create_page(settings: &crate::settings::Settings) -> Widget {
    let group = libadwaita::PreferenceGroup::builder()
        .title("Appearance")
        .build();

    let theme_row = ListBoxRow::builder()
        .title("Theme")
        .build();

    let theme_combo = ComboBox::new();
    theme_row.set_child(Some(theme_combo));

    let icon_theme_row = ListBoxRow::builder()
        .title("Icon Theme")
        .build();

    let icon_combo = ComboBox::new();
    icon_theme_row.set_child(Some(icon_combo));

    let cursor_row = ListBoxRow::builder()
        .title("Cursor Theme")
        .build();

    let cursor_combo = ComboBox::new();
    cursor_row.set_child(Some(cursor_combo));

    let font_row = ListBoxRow::builder()
        .title("Font")
        .build();

    let font_combo = ComboBox::new();
    font_row.set_child(Some(font_combo));

    group.add_child(Some(&theme_row));
    group.add_child(Some(&icon_theme_row));
    group.add_child(Some(&cursor_row));
    group.add_child(Some(&font_row));

    let box = libadwaita::Box::new(libadwaita::Orientation::Vertical, 0);
    box.append(Some(&group));

    box.upcast()
}