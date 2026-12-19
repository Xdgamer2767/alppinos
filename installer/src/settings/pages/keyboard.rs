use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Keyboard").build();
    let list = ListBox::builder().build();

    let layout_row = ListBoxRow::builder().title("Layout").build();
    list.append(&layout_row);

    let variant_row = ListBoxRow::builder().title("Variant").build();
    list.append(&variant_row);

    let options_row = ListBoxRow::builder().title("Options").build();
    list.append(&options_row);

    frame.set_child(Some(&list));
    frame.upcast()
}