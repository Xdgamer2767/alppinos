// AlppinOS Top Bar Widget
const { Gtk } = imports.gi;
const { Variable } = Ags.utils;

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

// Obtenemos ventana actual
function getWindowTitle() {
    const wlist = windows.getValue();
    if (!wlist || wlist.length === 0) return 'AlppinOS';
    const focused = wlist.find(w => w.focused);
    return focused && focused.title ? focused.title : 'AlppinOS';
}

// Clock
const now = Variable(new Date());
setInterval(() => { now.value = new Date(); }, 1000);

// Main Bar Widget
function AlppinBar() {
    const ws = workspaces.getValue();
    const title = getWindowTitle();

    return Gtk.Box {
        orientation: Gtk.Orientation.HORIZONTAL,
        css_name: 'bar',
        spacing: 8,
        children: [
            // Workspaces
            Gtk.Box {
                spacing: 4,
                children: ws.map((active, i) => Gtk.Button {
                    css_name: 'workspace-button',
                    label: (i + 1).toString(),
                    style_class: active ? ['active'] : [],
                    on_click: () => Hyprland.dispatch('workspace', `${i + 1}`),
                    on_scroll: (ev) => {
                        const dx = ev.get_delta_x();
                        if (dx > 0) Hyprland.dispatch('workspace', 'prev');
                        else Hyprland.dispatch('workspace', 'next');
                    },
                })
            },
            // Window Title
            Gtk.Label {
                label: title,
                css_name: 'window-title',
                max_width_chars: 50,
            },
            // Spacer
            Gtk.Box { hexpand: true },
            // System tray
            Gtk.Box { css_name: 'systray' },
            // Audio
            Gtk.Box { css_name: 'audio', children: [
                Gtk.Label { label: '' },
                Gtk.Label { label: '50%' },
            ]},
            // Network
            Gtk.Box { css_name: 'network', children: [
                Gtk.Label { label: '󰤣' },
            ]},
            // Bluetooth
            Gtk.Box { css_name: 'bluetooth', children: [
                Gtk.Label { label: '󰂯' },
            ]},
            // Battery
            Gtk.Box { css_name: 'battery', children: [
                Gtk.Label { label: '󰂄 100%' },
            ]},
            // Power
            Gtk.Button {
                css_name: 'power-button',
                label: '󰐥',
                on_click: () => Util.spawn(['ags', '-l', 'quicksettings']),
            },
        ],
    };
}

module.exports = { AlppinBar };