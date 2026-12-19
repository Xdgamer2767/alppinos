use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Privacy").build();
    let list = ListBox::builder().build();

    let lock_row = ListBoxRow::builder().title("Lock Screen").build();
    list.append(&lock_row);

    let recording_row = ListBoxRow::builder().title("Screen Recording").build();
    list.append(&recording_row);

    frame.set_child(Some(&list));
    frame.upcast()
}