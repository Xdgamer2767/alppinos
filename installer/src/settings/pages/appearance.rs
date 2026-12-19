use libadwaita::{Frame, ListBox, ListBoxRow, PreferencesWindow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder()
        .title("Appearance")
        .build();

    let list = ListBox::builder().build();

    // Theme section
    let theme_row = ListBoxRow::builder()
        .title("Theme")
        .build();
    list.append(&theme_row);

    // Icon theme section
    let icon_row = ListBoxRow::builder()
        .title("Icon Theme")
        .build();
    list.append(&icon_row);

    // Cursor theme section
    let cursor_row = ListBoxRow::builder()
        .title("Cursor Theme")
        .build();
    list.append(&cursor_row);

    frame.set_child(Some(&list));
    frame.upcast()
}