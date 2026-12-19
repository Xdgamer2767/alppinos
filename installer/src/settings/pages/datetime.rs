use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Date & Time").build();
    let list = ListBox::builder().build();

    let timezone_row = ListBoxRow::builder().title("Timezone").build();
    list.append(&timezone_row);

    let format_row = ListBoxRow::builder().title("Format").build();
    list.append(&format_row);

    let ntp_row = ListBoxRow::builder().title("NTP Sync").build();
    list.append(&ntp_row);

    frame.set_child(Some(&list));
    frame.upcast()
}