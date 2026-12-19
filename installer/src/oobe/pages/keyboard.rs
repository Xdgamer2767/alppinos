use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Keyboard Layout").build();

    let title = Label::builder()
        .label("Select your keyboard layout")
        .css_classes(&["heading", "label-large"])
        .build();

    frame.set_child(Some(&title));
    frame.upcast()
}