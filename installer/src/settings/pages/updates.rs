use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Updates").build();
    let list = ListBox::builder().build();

    let auto_update = ListBoxRow::builder().title("Automatic Updates").build();
    list.append(&auto_update);

    let check_row = ListBoxRow::builder().title("Check for Updates").build();
    list.append(&check_row);

    let notify_row = ListBoxRow::builder().title("Notify when updates are available").build();
    list.append(&notify_row);

    frame.set_child(Some(&list));
    frame.upcast()
}