// AlppinOS Dock Widget
const { Gtk } = imports.gi;
const { Variable } = Ags.utils;

// Apps configuration
const pinnedApps = [
    { desktop: 'org.mozilla.firefox.desktop', name: 'Firefox', icon: 'firefox' },
    { desktop: 'org.gnome.Nautilus.desktop', name: 'Nautilus', icon: 'folder' },
    { desktop: 'org.gnome.Terminal.desktop', name: 'Terminal', icon: 'utilities-terminal' },
    { desktop: 'code.desktop', name: 'VS Code', icon: 'code-insiders' },
    { desktop: 'org.gnome.TextEditor.desktop', name: 'Texto', icon: 'accessories-text-editor' },
];

// Magnification state
const magnify = Variable(false);

// Get running applications
function getRunningApps() {
    const running = new Set();
    Util.wn.list().forEach(w => {
        if (w.type === 0 && w.Pid !== 0) {
            running.add(w.class);
        }
    });
    return running;
}

// Dock Item Widget
function DockItem({ app, running }) {
    return Gtk.Button {
        css_name: 'dock-item',
        style_class: running ? ['running'] : [],
        spacing: 4,
        children: [
            Gtk.Image {
                icon_size: 32,
                icon_name: app.icon,
            },
            // Tooltip
        ],
        on_click: () => Util.spawn(['gtk-launch', app.desktop.split('.')[0]]),
        on_middle_click: () => Util.spawn(['pkill', '-f', app.desktop]),
    };
}

// Main Dock Widget
function AlppinDock() {
    const runningSet = getRunningApps();

    return Gtk.Box {
        css_name: 'dock',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 8,
        children: [
            // Spacer
            Gtk.Box { hexpand: true },
            // Dock items
            Gtk.Box {
                spacing: 8,
                children: pinnedApps.map(app => {
                    const isRunning = runningSet.has(app.desktop) || runningSet.has(app.name);
                    return DockItem({ app, running: isRunning });
                })
            },
            // Spacer
            Gtk.Box { hexexpand: true },
        ],
    };
}

module.exports = { AlppinDock };