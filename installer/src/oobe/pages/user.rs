use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("User Account").build();

    let title = Label::builder()
        .label("Create your user account")
        .css_classes(&["heading", "label-large"])
        .build();

    let note = Label::builder()
        .label("Your user account will be used to log in to AlppinOS.")
        .wrap(true)
        .maximum_width_chars(60)
        .css_classes(&["label-secondary"])
        .build();

    frame.set_child(Some(&title));
    frame.append(Some(&note));
    frame.upcast()
}