use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Users").build();
    let list = ListBox::builder().build();

    let auto_login = ListBoxRow::builder().title("Automatic Login").build();
    list.append(&auto_login);

    let lock_screen = ListBoxRow::builder().title("Lock Screen on Suspend").build();
    list.append(&lock_screen);

    frame.set_child(Some(&list));
    frame.upcast()
}