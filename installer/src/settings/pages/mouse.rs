use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Mouse & Touchpad").build();
    let list = ListBox::builder().build();

    let natural_scroll = ListBoxRow::builder().title("Natural Scroll").build();
    list.append(&natural_scroll);

    let accel_row = ListBoxRow::builder().title("Acceleration").build();
    list.append(&accel_row);

    let left_handed = ListBoxRow::builder().title("Left-handed").build();
    list.append(&left_handed);

    frame.set_child(Some(&list));
    frame.upcast()
}