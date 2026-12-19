use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Network").build();

    let title = Label::builder()
        .label("Connect to Wi-Fi (optional)")
        .css_classes(&["heading", "label-large"])
        .build();

    let note = Label::builder()
        .label("You can skip this step and connect later using the Settings app.")
        .wrap(true)
        .maximum_width_chars(60)
        .css_classes(&["label-secondary"])
        .build();

    frame.set_child(Some(&title));
    frame.append(Some(&note));
    frame.upcast()
}