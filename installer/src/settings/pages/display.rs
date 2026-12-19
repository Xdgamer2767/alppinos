use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Display").build();
    let list = ListBox::builder().build();

    let night_light_row = ListBoxRow::builder().title("Night Light").build();
    list.append(&night_light_row);

    let resolution_row = ListBoxRow::builder().title("Resolution").build();
    list.append(&resolution_row);

    let scale_row = ListBoxRow::builder().title("Scale").build();
    list.append(&scale_row);

    frame.set_child(Some(&list));
    frame.upcast()
}