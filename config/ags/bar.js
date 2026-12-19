// AlppinOS Top Bar - AGS Widget
const { Gtk, Gio } = imports.gi;
const { Variable, useState, useEffect } = Ags.utils;
const App = Ags.Application;

// Estado de ventanas
const windows = Variable([]);

// Observar cambios en ventanas
Util.connect('wn', 'focus-window-status-changed', () => {
    const wn_windows = Util.wn.list().filter(w => w.type === 0);
    windows.value = wn_windows;
});

// Workspaces
const workspaces = Variable(Array(10).fill(false));

// Relación con Hyprland
Hyprland.connect('workspace-changed', (sig, data) => {
    const ws = parseInt(data.workspace.id);
    const newWorkspaces = Array(10).fill(false);
    newWorkspaces[ws - 1] = true;
    workspaces.value = newWorkspaces;
});

// Función para crea botones de workspace
function WorkspaceButton({WS, ws_index}) {
    return Gtk.Button {
        css_name: 'workspace-button',
        label: (ws_index + 1).toString(),
        class: {
            'active': ws,
        },
        on_click: () => {
            Hyprland.dispatch('workspace', `${ws_index + 1}`);
        },
        on_scroll: (event) => {
            const dx = event.get_delta_x();
            if (dx > 0) {
                Hyprland.dispatch('workspace', 'prev');
            } else {
                Hyprland.dispatch('workspace', 'next');
            }
        },
    };
}

// Window Title
function WindowTitle() {
    const [window, setWindow] = useState(windows);

    if (!window || window.focused.length === 0) {
        return Gtk.Label {
            label: 'AlppinOS',
            css_name: 'window-title',
        };
    }

    const focused = window.focused[0];
    return Gtk.Label {
        label: focused.title || focused.class || 'Unknown',
        css_name: 'window-title',
        max_width_chars: 50,
    };
}

// Clock
const now = Variable(new Date());
setInterval(() => {
    now.value = new Date();
}, 1000);

function Clock() {
    const date = now.bind().value;

    const formatTime = (d) => {
        return d.toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    };

    const formatDate = (d) => {
        return d.toLocaleDateString('es-ES', { weekday: 'short', day: 'numeric', month: 'short' });
    };

    return Gtk.Box {
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 2,
        children: [
            Gtk.Label {
                label: formatTime(date),
                css_name: 'clock',
                on_click: () => Util.spawn(['ags', '-l', 'quicksettings']),
            },
            Gtk.Label {
                label: formatDate(date),
                css_name: 'date',
                visible: false,
                on_enter_notify_event: () => {
                    const tooltip = new Gtk.Window {
                        title: '',
                        type: Gtk.WindowType.POPUP,
                        children: [Gtk.Label {
                            label: date.toLocaleDateString('es-ES', {
                                weekday: 'long',
                                year: 'numeric',
                                month: 'long',
                                day: 'numeric'
                            })
                        }],
                    };
                    tooltip.show();
                    return true;
                }
            }
        ]
    };
}

// System Tray
function SystemTray() {
    return Gtk.Box {
        css_name: 'systray',
    };
}

// Audio Module
function AudioModule() {
    const [volume, setVolume] = useState(50);
    const [muted, setMuted] = useState(false);

    Util.spawn('wpctl get-volume @DEFAULT_AUDIO_SINK@')
        .then(output => {
            const vol = parseFloat(output);
            setVolume(Math.round(vol * 100));
        });

    return Gtk.Box {
        css_name: 'audio',
        children: [
            Gtk.Label { label: '' },
            Gtk.Label { label: `${volume}%` },
        ]
    };
}

// Network Module
function NetworkModule() {
    const [connected, setConnected] = useState(true);
    const [wifi, setWifi] = useState(true);

    // Check connection
    Util.spawn('nmcli -t -f STATE g')
        .then(output => {
            setConnected(output.trim() === 'connected');
        });

    // Check wifi
    Util.spawn('nmcli -t -f WIFI STATE g')
        .then(output => {
            setWifi(output.trim() === 'enabled');
        });

    const getIcon = () => {
        if (!connected) return '󰖪';
        if (wifi) return '󰤣';
        return '󰈀';
    };

    return Gtk.Box {
        css_name: 'network',
        children: [
            Gtk.Label { label: getIcon() },
        ]
    };
}

// Bluetooth Module
function BluetoothModule() {
    const [powered, setPowered] = useState(false);

    Util.spawn('bluetoothctl show | grep Powered')
        .then(output => {
            setPowered(output.includes('yes'));
        });

    const getIcon = () => {
        if (!powered) return '󰂲';
        return '󰂯';
    };

    return Gtk.Box {
        css_name: 'bluetooth',
        children: [
            Gtk.Label { label: getIcon() },
        ]
    };
}

// Battery Module
function BatteryModule() {
    const [percent, setPercent] = useState(100);
    const [charging, setCharging] = useState(false);

    Util.spawn('cat /sys/class/power_supply/BAT0/capacity 2>/dev/null || echo 100')
        .then(output => setPercent(parseInt(output)));

    Util.spawn('cat /sys/class/power_supply/BAT0/status 2>/dev/null || echo "Discharging"')
        .then(output => setCharging(output.includes('Charging') || output.includes('Full')));

    const getIcon = () => {
        if (charging) return '󰂄';
        if (percent > 80) return '󰁹';
        if (percent > 60) return '󰂂';
        if (percent > 40) return '󰂁';
        if (percent > 20) return '󰂀';
        return '󰁺';
    };

    return Gtk.Box {
        css_name: 'battery',
        children: [
            Gtk.Label { label: getIcon() },
            Gtk.Label { label: `${percent}%` },
        ]
    };
}

// Power Menu
function PowerButton() {
    const menu = Gtk.Menu {
        children: [
            Gtk.MenuItem {
                label: 'Bloquear',
                icon: 'system-lock-screen-symbolic',
                on_activate: () => Util.spawn('gtklock'),
            },
            Gtk.MenuItem {
                label: 'Cerrar sesión',
                icon: 'system-logout-symbolic',
                on_activate: () => {
                    Util.spawn('loginctl kill-session $XDG_SESSION_ID');
                },
            },
            Gtk.MenuItem {
                label: 'Suspendir',
                icon: 'system-suspend-hybrid-symbolic',
                on_activate: () => Util.spawn('systemctl suspend'),
            },
            Gtk.MenuItem {
                label: 'Reiniciar',
                icon: 'system-restart-symbolic',
                on_activate: () => Util.spawn('systemctl reboot'),
            },
            Gtk.MenuItem {
                label: 'Apagar',
                icon: 'system-shutdown-symbolic',
                on_activate: () => Util.spawn('systemctl poweroff'),
            },
        ]
    };

    return Gtk.Button {
        css_name: 'power-button',
        label: '󰐥',
        on_click: () => menu.popup_at_pointer(null),
    };
}

// Main Bar
function AlppinBar() {
    return Gtk.Box {
        orientation: Gtk.Orientation.HORIZONTAL,
        css_name: 'bar',
        spacing: 8,
        children: [
            Gtk.Box {
                spacing: 4,
                children: workspaces.bind().value.map((ws, i) => WorkspaceButton({WS: ws, ws_index: i})),
            },
            WindowTitle(),
            Gtk.Box {
                spacing: 8,
                hexpand: true,
            },
            Gtk.Box {
                spacing: 8,
                children: [
                    SystemTray(),
                    AudioModule(),
                    NetworkModule(),
                    BluetoothModule(),
                    BatteryModule(),
                    PowerButton(),
                ]
            }
        ]
    };
}

App.register_jsonc('/shared/config.jsonc')
    .add_startup((app) => {
        app.connect('daemon-state-changed', () => {
            // Initialize
        });
    });