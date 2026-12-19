use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Power").build();
    let list = ListBox::builder().build();

    let lid_row = ListBoxRow::builder().title("Auto suspend when lid closed").build();
    list.append(&lid_row);

    let suspend_row = ListBoxRow::builder().title("Automatic suspend").build();
    list.append(&suspend_row);

    frame.set_child(Some(&list));
    frame.upcast()
}