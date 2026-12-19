use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Bluetooth").build();
    let list = ListBox::builder().build();

    let enabled_row = ListBoxRow::builder().title("Enable Bluetooth").build();
    list.append(&enabled_row);

    let devices_row = ListBoxRow::builder().title("Paired Devices").build();
    list.append(&devices_row);

    frame.set_child(Some(&list));
    frame.upcast()
}