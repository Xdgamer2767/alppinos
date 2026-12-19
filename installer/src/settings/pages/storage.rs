use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Storage").build();
    let list = ListBox::builder().build();

    let mount_row = ListBoxRow::builder().title("Auto-mount removable media").build();
    list.append(&mount_row);

    let cache_row = ListBoxRow::builder().title("File History").build();
    list.append(&cache_row);

    frame.set_child(Some(&list));
    frame.upcast()
}