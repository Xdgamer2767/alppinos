use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Languages").build();
    let list = ListBox::builder().build();

    let language_row = ListBoxRow::builder().title("Language").build();
    list.append(&language_row);

    let format_row = ListBoxRow::builder().title("Formats").build();
    list.append(&format_row);

    let regions_row = ListBoxRow::builder().title("Regional Format").build();
    list.append(&regions_row);

    frame.set_child(Some(&list));
    frame.upcast()
}