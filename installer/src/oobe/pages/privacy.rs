use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Privacy").build();

    let title = Label::builder()
        .label("Privacy Settings")
        .css_classes(&["heading", "label-large"])
        .build();

    let note = Label::builder()
        .label("These settings can be changed later in the Settings app.")
        .wrap(true)
        .maximum_width_chars(60)
        .css_classes(&["label-secondary"])
        .build();

    frame.set_child(Some(&title));
    frame.append(Some(&note));
    frame.upcast()
}