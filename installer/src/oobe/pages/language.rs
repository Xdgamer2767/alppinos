use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Language").build();

    let title = Label::builder()
        .label("Select your language")
        .css_classes(&["heading", "label-large"])
        .build();

    frame.set_child(Some(&title));
    frame.upcast()
}