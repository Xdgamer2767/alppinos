use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Notifications").build();
    let list = ListBox::builder().build();

    let enabled_row = ListBoxRow::builder().title("Enable Notifications").build();
    list.append(&enabled_row);

    let dnd_row = ListBoxRow::builder().title("Do Not Disturb").build();
    list.append(&dnd_row);

    let apps_row = ListBoxRow::builder().title("App Notifications").build();
    list.append(&apps_row);

    frame.set_child(Some(&list));
    frame.upcast()
}