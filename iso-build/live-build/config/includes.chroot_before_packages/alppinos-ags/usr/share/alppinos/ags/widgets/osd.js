// AlppinOS OSD (On Screen Display) Widget
const { Gtk } = imports.gi;
const { Variable } = Ags.utils;

// OSD State
const volume = Variable(50);
const muted = Variable(false);
const brightness = Variable(100);

// Volume OSD
function VolumeOSD() {
    return Gtk.Box {
        css_name: 'osd',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 12,
        children: [
            Gtk.Label {
                label: muted.getValue() ? '󰖁' : '',
                css_name: 'osd-icon',
            },
            Gtk.Box {
                css_name: 'osd-bar',
                orientation: Gtk.Orientation.HORIZONTAL,
                spacing: 8,
                children: [
                    Gtk.ProgressBar {
                        fraction: volume.getValue() / 100,
                        css_name: 'osd-bar-progress',
                        hexpand: true,
                    }
                ]
            },
            Gtk.Label {
                label: `${volume.getValue()}%`,
                css_name: 'osd-value',
            }
        ]
    };
}

// Brightness OSD
function BrightnessOSD() {
    return Gtk.Box {
        css_name: 'osd',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 12,
        children: [
            Gtk.Label {
                label: '�gam',
                css_name: 'osd-icon',
            },
            Gtk.Box {
                css_name: 'osd-bar',
                orientation: Gtk.Orientation.HORIZONTAL,
                spacing: 8,
                children: [
                    Gtk.ProgressBar {
                        fraction: brightness.getValue() / 100,
                        css_name: 'osd-bar-progress',
                        hexexpand: true,
                    }
                ]
            },
            Gtk.Label {
                label: `${brightness.getValue()}%`,
                css_name: 'osd-value',
            }
        ]
    };
}

// Media OSD
function MediaOSD() {
    const [title, artist] = ['Unknown', 'Unknown'];

    return Gtk.Box {
        css_name: 'osd-media',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 12,
        children: [
            Gtk.Image {
                icon_size: 64,
                icon_name: 'audio-x-generic',
            },
            Gtk.Box {
                orientation: Gtk.Orientation.VERTICAL,
                hexexpand: true,
                spacing: 4,
                children: [
                    Gtk.Label {
                        label: title,
                        css_name: 'media-title',
                    },
                    Gtk.Label {
                        label: artist,
                        css_name: 'media-artist',
                    }
                ]
            }
        ]
    };
}

// Main OSD Widget
function AlppinOSD() {
    return Gtk.Box {
        css_name: 'osd-container',
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 8,
        children: [
            VolumeOSD(),
            BrightnessOSD(),
            MediaOSD(),
        ]
    };
}

module.exports = { AlppinOSD, volume, muted, brightness };