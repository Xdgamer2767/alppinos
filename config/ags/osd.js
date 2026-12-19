// AlppinOS OSD - On Screen Display
const { Gtk } = imports.gi;
const { Variable, useState, useEffect } = Ags.utils;
const App = Ags.Application;

// Estado del OSD
const volume = Variable(50);
const muted = Variable(false);
const brightness = Variable(100);
const media = Variable(null);

// Volume OSD
function VolumeOSD() {
    const [visible, setVisible] = useState(false);

    // Escuchar cambios de volumen
    Util.spawn('wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null || echo 0')
        .then(output => {
            const vol = parseFloat(output);
            if (!isNaN(vol)) {
                volume.setValue(Math.round(vol * 100));
            }
        });

    Util.spawn('wpctl get-mute @DEFAULT_AUDIO_SINK@ 2>/dev/null || echo 0')
        .then(output => muted.setValue(output.includes('yes')));

    return Gtk.Box {
        css_name: 'osd',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 12,
        children: [
            Gtk.Label {
                label: muted.bind().value ? '󰖁' : '',
                css_name: 'osd-icon',
            },
            Gtk.Box {
                css_name: 'osd-bar',
                orientation: Gtk.Orientation.HORIZONTAL,
                spacing: 8,
                children: [
                    Gtk.ProgressBar {
                        fraction: volume.bind().value / 100,
                        css_name: 'osd-bar-progress',
                        hexpand: true,
                    }
                ]
            },
            Gtk.Label {
                label: volume.bind().value.map(v => `${v}%`),
                css_name: 'osd-value',
            }
        ]
    };
}

// Brightness OSD
function BrightnessOSD() {
    Util.spawn('brightnessctl get 2>/dev/null || echo 100')
        .then(output => {
            const max = 100;
            const val = parseInt(output) || 100;
            brightness.setValue(Math.round((val / max) * 100));
        });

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
                        fraction: brightness.bind().value / 100,
                        css_name: 'osd-bar-progress',
                        hexexpand: true,
                    }
                ]
            },
            Gtk.Label {
                label: brightness.bind().value.map(v => `${v}%`),
                css_name: 'osd-value',
            }
        ]
    };
}

// Media OSD
function MediaOSD() {
    const [track, setTrack] = useState(null);

    // Escuchar cambios de medios
    Util.spawn('playerctl metadata --format "\\n{{xesam:title}}\\n{{xesam:artist}}\\n{{mpris:length}}"'
        .split('\n')
        .filter(line => line.trim())
        .map(line => ({ title: line })))
        .then(result => {
            if (result.length >= 2) {
                media.setValue({
                    title: result[0].title || 'Unknown Title',
                    artist: result[1].title || 'Unknown Artist',
                    duration: result[2]?.title || '0'
                });
            }
        });

    if (!media.getValue()) {
        return null;
    }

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
                hexpand: true,
                spacing: 4,
                children: [
                    Gtk.Label {
                        label: media.bind().value.map(m => m.title || 'Title'),
                        css_name: 'media-title',
                    },
                    Gtk.Label {
                        label: media.bind().value.map(m => m.artist || 'Artist'),
                        css_name: 'media-artist',
                    }
                ]
            }
        ]
    };
}

// OSD Container (posicionado en bottom center)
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

// OSD Manager - Maneja la aparición/desaparición del OSD
const OSDManager = {
    visible: false,
    timeout: null,

    show: (component) => {
        if (OSDManager.timeout) {
            clearTimeout(OSDManager.timeout);
        }

        // Mostrar OSD
        App.set_overlay_child(0, component);

        OSDManager.timeout = setTimeout(() => {
            App.remove_overlay_child(0);
        }, 3000);
    },

    hide: () => {
        if (OSDManager.timeout) {
            clearTimeout(OSDManager.timeout);
        }
        App.remove_overlay_child(0);
    }
};

// Keybindings para OSD
App.register_jsonc('/shared/config.jsonc')
    .add_startup((app) => {
        // Volume keys
        app.connect_keybind('volume-up', () => {
            Util.spawn('wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%+');
            VolumeOSD();
        });

        app.connect_keybind('volume-down', () => {
            Util.spawn('wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-');
            VolumeOSD();
        });

        app.connect_keybind('volume-mute', () => {
            Util.spawn('wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle');
            VolumeOSD();
        });

        // Brightness keys
        app.connect_keybind('brightness-up', () => {
            Util.spawn('brightnessctl set 5%+');
            BrightnessOSD();
        });

        app.connect_keybind('brightness-down', () => {
            Util.spawn('brightnessctl set 5%-');
            BrightnessOSD();
        });
    });