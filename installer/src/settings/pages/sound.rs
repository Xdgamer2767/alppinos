use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Sound").build();
    let list = ListBox::builder().build();

    let volume_row = ListBoxRow::builder().title("Volume").build();
    list.append(&volume_row);

    let output_row = ListBoxRow::builder().title("Output Device").build();
    list.append(&output_row);

    let input_row = ListBoxRow::builder().title("Input Device").build();
    list.append(&input_row);

    frame.set_child(Some(&list));
    frame.upcast()
}