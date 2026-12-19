// AlppinOS Quick Settings Widget
const { Gtk } = imports.gi;
const { Variable } = Ags.utils;

// Quick Settings State
const wifiConnected = Variable(false);
const wifiEnabled = Variable(true);
const bluetoothConnected = Variable(false);
const bluetoothEnabled = Variable(false);
const brightness = Variable(100);
const volume = Variable(50);
const muted = Variable(false);
const nightLight = Variable(false);
const airplaneMode = Variable(false);

// Network State
Util.spawn('nmcli -t -f STATE g')
    .then(output => wifiConnected.setValue(output.trim() === 'connected'));

Util.spawn('nmcli -t -f WIFI STATE g')
    .then(output => wifiEnabled.setValue(output.trim() === 'enabled'));

// Bluetooth State
Util.spawn('bluetoothctl show | grep Powered')
    .then(output => bluetoothEnabled.setValue(output.includes('yes')));

// Brightness
Util.spawn('brightnessctl get 2>/dev/null || echo 100')
    .then(output => {
        const max = 100;
        const val = parseInt(output) || 100;
        brightness.setValue(Math.round((val / max) * 100));
    });

// Volume
Util.spawn('wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null || echo 0')
    .then(output => {
        const vol = parseFloat(output);
        if (!isNaN(vol)) volume.setValue(Math.round(vol * 100));
    });

Util.spawn('wpctl get-mute @DEFAULT_AUDIO_SINK@ 2>/dev/null || echo 0')
    .then(output => muted.setValue(output.includes('yes')));

// Network functions
function toggleWifi() {
    if (wifiEnabled.getValue()) {
        Util.spawn('nmcli radio wifi off');
        wifiEnabled.setValue(false);
    } else {
        Util.spawn('nmcli radio wifi on');
        wifiEnabled.setValue(true);
    }
}

function toggleBluetooth() {
    if (bluetoothEnabled.getValue()) {
        Util.spawn('bluetoothctl power off');
        bluetoothEnabled.setValue(false);
    } else {
        Util.spawn('bluetoothctl power on');
        bluetoothEnabled.setValue(true);
    }
}

function setBrightness(value) {
    Util.spawn(`brightnessctl set ${value}%`);
    brightness.setValue(value);
}

function setVolume(value) {
    Util.spawn(`wpctl set-volume @DEFAULT_AUDIO_SINK@ ${value}%`);
    volume.setValue(value);
}

function toggleMute() {
    Util.spawn('wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle');
    muted.setValue(!muted.getValue());
}

function toggleNightLight() {
    nightLight.setValue(!nightLight.getValue());
}

function toggleAirplaneMode() {
    airplaneMode.setValue(!airplaneMode.getValue());
    if (airplaneMode.getValue()) {
        Util.spawn('nmcli radio wifi off');
    } else {
        Util.spawn('nmcli radio wifi on');
    }
}

// Wifi Section
function WifiSection() {
    return Gtk.Box {
        css_name: 'qs-section',
        spacing: 8,
        children: [
            Gtk.Label {
                label: 'WiFi',
                css_name: 'qs-title',
            },
            Gtk.ToggleButton {
                active: wifiEnabled.getValue(),
                on_toggled: toggleWifi,
                children: [
                    Gtk.Label {
                        label: wifiEnabled.getValue() ? '󰤰' : '󰤯',
                    },
                    Gtk.Label {
                        label: wifiEnabled.getValue() ? 'Desactivado' : 'Activado',
                    }
                ]
            }
        ]
    };
}

// Bluetooth Section
function BluetoothSection() {
    return Gtk.Box {
        css_name: 'qs-section',
        spacing: 8,
        children: [
            Gtk.Label {
                label: 'Bluetooth',
                css_name: 'qs-title',
            },
            Gtk.ToggleButton {
                active: bluetoothEnabled.getValue(),
                on_toggled: toggleBluetooth,
                children: [
                    Gtk.Label {
                        label: bluetoothEnabled.getValue() ? '󰂯' : '󰂲',
                    },
                    Gtk.Label {
                        label: bluetoothEnabled.getValue() ? 'Conectado' : 'Desconectado',
                    }
                ]
            }
        ]
    };
}

// Brightness Section
function BrightnessSection() {
    return Gtk.Box {
        css_name: 'qs-section',
        spacing: 8,
        children: [
            Gtk.Label {
                label: 'Pantalla',
                css_name: 'qs-title',
            },
            Gtk.Box {
                spacing: 8,
                children: [
                    Gtk.Label { label: '' },
                    Gtk.ProgressBar {
                        fraction: brightness.getValue() / 100,
                        hexpand: true,
                    }
                ]
            },
            Gtk.SpinButton {
                adjustment: new Gtk.Adjustment({
                    value: brightness.getValue(),
                    lower: 0,
                    upper: 100,
                    step_increment: 5,
                    page_increment: 10,
                }),
                width_request: 60,
                on_value_changed: (spin) => setBrightness(Math.round(spin.get_value() * 100) / 100),
            }
        ]
    };
}

// Volume Section
function VolumeSection() {
    return Gtk.Box {
        css_name: 'qs-section',
        spacing: 8,
        children: [
            Gtk.Label {
                label: 'Audio',
                css_name: 'qs-title',
            },
            Gtk.Box {
                spacing: 8,
                children: [
                    Gtk.Image {
                        icon_name: muted.getValue() ? 'audio-volume-muted-symbolic' : 'audio-volume-high-symbolic',
                    },
                    Gtk.ProgressBar {
                        fraction: muted.getValue() ? 0 : volume.getValue() / 100,
                        hexexpand: true,
                    },
                    Gtk.SpinButton {
                        adjustment: new Gtk.Adjustment({
                            value: volume.getValue(),
                            lower: 0,
                            upper: 100,
                            step_increment: 5,
                            page_increment: 10,
                        }),
                        width_request: 60,
                        on_value_changed: (spin) => setVolume(Math.round(spin.get_value() * 100) / 100),
                    }
                ]
            },
            Gtk.ToggleButton {
                active: muted.getValue(),
                on_toggled: toggleMute,
                label: muted.getValue() ? 'Silenciar' : 'Mute',
            }
        ]
    };
}

// Power Menu
function PowerButtons() {
    return Gtk.Box {
        css_name: 'qs-power-buttons',
        spacing: 8,
        children: [
            Gtk.Button {
                label: 'Bloquear',
                css_name: 'qs-power-button',
                on_activate: () => Util.spawn(['gtklock']),
            },
            Gtk.Button {
                label: 'Cerrar sesión',
                css_name: 'qs-power-button',
                on_activate: () => Util.spawn(['loginctl', 'kill-session', '$XDG_SESSION_ID']),
            },
            Gtk.Button {
                label: 'Suspender',
                css_name: 'qs-power-button',
                on_activate: () => Util.spawn(['systemctl', 'suspend']),
            },
            Gtk.Button {
                label: 'Reiniciar',
                css_name: 'qs-power-button',
                on_activate: () => Util.spawn(['systemctl', 'reboot']),
            },
            Gtk.Button {
                label: 'Apagar',
                css_name: 'qs-power-button destructive',
                on_activate: () => Util.spawn(['systemctl', 'poweroff']),
            },
        ]
    };
}

// Main Quick Settings Widget
function AlppinQuickSettings() {
    return Gtk.Box {
        css_name: 'quicksettings',
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 16,
        children: [
            Gtk.Label {
                label: 'Configuración rápida',
                css_name: 'qstr-title',
            },
            WifiSection(),
            BluetoothSection(),
            Gtk.Separator {},
            BrightnessSection(),
            VolumeSection(),
            Gtk.Separator {},
            Gtk.Box {
                css_name: 'qs-section',
                spacing: 8,
                children: [
                    Gtk.ToggleButton {
                        active: nightLight.getValue(),
                        on_toggled: toggleNightLight,
                        children: [
                            Gtk.Label { label: '🌙' },
                            Gtk.Label { label: 'Night Light' },
                        ]
                    },
                    Gtk.ToggleButton {
                        active: airplaneMode.getValue(),
                        on_toggled: toggleAirplaneMode,
                        children: [
                            Gtk.Label { label: '✈️' },
                            Gtk.Label { label: 'Modo avión' },
                        ]
                    },
                ]
            },
            Gtk.Separator {},
            PowerButtons(),
        ]
    };
}

module.exports = { AlppinQuickSettings };