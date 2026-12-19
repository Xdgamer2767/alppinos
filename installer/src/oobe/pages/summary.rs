use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().title("Summary").build();

    let title = Label::builder()
        .label("Ready to Install")
        .css_classes(&["heading", "label-large"])
        .build();

    let note = Label::builder()
        .label("Review your settings:\n\n- Language: English\n- Timezone: UTC\n- Keyboard: US\n- Privacy: Enabled")
        .wrap(true)
        .maximum_width_chars(60)
        .build();

    frame.set_child(Some(&title));
    frame.append(Some(&note));
    frame.upcast()
}