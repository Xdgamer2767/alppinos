use libadwaita::{Frame, Label, ListBox, Widget};

pub fn create_page() -> Widget {
    let frame = Frame::builder().build();

    let title = Label::builder()
        .label("Welcome to AlppinOS")
        .css_classes(&["heading", "label-large"])
        .build();

    let subtitle = Label::builder()
        .label("Let's set up your system. This will only happen once.\n\nAlppinOS is a macOS-style Linux distribution built on Debian Trixie.\nIt uses Hyprland as the Wayland compositor and AGS for the macOS-style UI.")
        .wrap(true)
        .maximum_width_chars(60)
        .build();

    frame.set_child(Some(&title));
    frame.append(Some(&subtitle));

    frame.upcast()
}