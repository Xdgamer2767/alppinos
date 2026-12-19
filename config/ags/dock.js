// AlppinOS Dock - macOS Style
const { Gtk, Gio } = imports.gi;
const { Variable, useState, useEffect } = Ags.utils;
const App = Ags.Application;

// Estado de aplicaciones de AGS config
const pinnedApps = [
    { desktop: 'org.mozilla.firefox.desktop', name: 'Firefox', icon: 'firefox' },
    { desktop: 'org.gnome.Nautilus.desktop', name: 'Nautilus', icon: 'folder' },
    { desktop: 'org.gnome.Terminal.desktop', name: 'Terminal', icon: 'utilities-terminal' },
    { desktop: 'code.desktop', name: 'VS Code', icon: 'code' },
    { desktop: 'org.gnome.TextEditor.desktop', name: 'Texto', icon: 'accessories-text-editor' },
];

// Apps desplegables
const apps = [
    { desktop: 'org.gnome.Calculator.desktop', name: 'Calculadora', icon: 'calculator' },
    { desktop: 'org.gnome.Calendar.desktop', name: 'Calendario', icon: 'calendar' },
    { desktop: 'org.gnome.Weather.desktop', name: 'Clima', icon: 'weather-clear' },
    { desktop: 'org.gnome.SystemMonitor.desktop', name: 'Monitor', icon: 'system-monitor' },
];

// Estado de ventanas
const windows = Variable([]);

// Observar aplicaciones en ejecución
function getRunningApps() {
    const running = new Set();
    Util.wn.list().forEach(w => {
        if (w.type === 0 && w Pid !== 0) {
            running.add(w.class);
        }
    });
    return running;
}

// Magnificación del dock
const magnify = Variable(false);
const magnificationFactor = Variable(1.8);

// Dock Item
function DockItem({ app, running }) {
    const [isHovered, setIsHovered] = useState(false);

    return Gtk.Button {
        css_name: 'dock-item',
        class: {
            'pinned': true,
            'running': running,
            'magnified': isHovered || magnify.value,
        },
        spacing: 4,
        children: [
            Gtk.Image {
                icon_size: 32,
                icon_name: app.icon,
            },
            Gtk.Label {
                label: app.name,
                visible: false,
                css_name: 'dock-tooltip',
                max_width_chars: 15,
            }
        ],
        on_enter_notify_event: () => {
            setIsHovered(true);
            return true;
        },
        on_leave_notify_event: () => {
            setIsHovered(false);
            return true;
        },
        on_click: () => {
            // Lanzar o enfocar aplicación
            Util.spawn(`dbus-send --session --dest=org.freedesktop.DBus org.freedesktop.DBus.ListNames | grep "${app.desktop}" || gtk-launch ${app.desktop}`);
        },
        on_middle_click: () => {
            // Cerrar aplicación
            Util.spawn(`pkill -f "${app.desktop}"`);
        },
    };
}

// Dock Spacer
function DockSpacer() {
    return Gtk.Box {
        hexpand: true,
    };
}

// Main Dock
function AlppinDock() {
    const [runningApps, setRunningApps] = useState(new Set());

    // Actualizar aplicaciones en ejecución
    const updateRunning = () => {
        const running = getRunningApps();
        setRunningApps(running);

        // Marcar apps pinned que estén en ejecución
        const runningDesktops = new Set();
        Util.wn.list().forEach(w => {
            if (w.type === 0 && w Pid !== 0) {
                // buscar desktop ID
                Util.spawn(`xprop -id ${w.window} WM_CLASS 2>/dev/null || echo ""`)
                    .then(output => {
                        const match = output.match(/"([^"]+)"/g);
                        if (match && match.length >= 2) {
                            runningDesktops.add(match[1]);
                        }
                    });
            }
        });
    };

    // Actualizar cada 5 segundos
    Interval.new(5000, updateRunning);

    // Crear items para apps pinned
    const runningSet = runningApps;

    return Gtk.Box {
        css_name: 'dock',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 8,
        children: [
            DockSpacer(),
            Gtk.Box {
                spacing: 8,
                children: pinnedApps.map(app => {
                    const isRunning = runningSet.has(app.desktop) || runningSet.has(app.name);
                    return DockItem({ app, running: isRunning });
                }),
            },
            DockSpacer(),
        ]
    };
}

App.register_jsonc('/shared/config.jsonc')
    .add_startup((app) => {
        app.connect('daemon-state-changed', () => {});
    });