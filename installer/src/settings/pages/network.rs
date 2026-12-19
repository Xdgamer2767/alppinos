use libadwaita::{Frame, ListBox, ListBoxRow, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder()
        .title("Network")
        .build();

    let list = ListBox::builder().build();

    let wifi_row = ListBoxRow::builder()
        .title("WiFi")
        .build();
    list.append(&wifi_row);

    let ethernet_row = ListBoxRow::builder()
        .title("Ethernet")
        .build();
    list.append(&ethernet_row);

    let proxy_row = ListBoxRow::builder()
        .title("Proxy")
        .build();
    list.append(&proxy_row);

    frame.set_child(Some(&list));
    frame.upcast()
}