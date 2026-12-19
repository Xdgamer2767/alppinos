// AlppinOS Notifications Widget
const { Gtk } = imports.gi;
const { Variable } = Ags.utils;

// Notifications state
const notifications = Variable([]);

// DND Mode
const dndEnabled = Variable(false);

// Add notification
function addNotification(notif) {
    const current = notifications.getValue();
    notifications.setValue([
        {
            ...notif,
            id: notif.id || Math.random().toString(36).substr(2, 9)
        },
        ...current.slice(0, 49)
    ]);
}

// Clear all notifications
function clearAll() {
    notifications.setValue([]);
}

// Toggle DND
function toggleDND() {
    dndEnabled.setValue(!dndEnabled.getValue());
}

// Notification Item
function NotificationItem({ notification }) {
    return Gtk.Box {
        css_name: 'notification',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 8,
        children: [
            Gtk.Image {
                icon_size: 24,
                icon_name: notification.icon || 'dialog-information',
            },
            Gtk.Box {
                orientation: Gtk.Orientation.VERTICAL,
                hexpand: true,
                spacing: 2,
                children: [
                    Gtk.Label {
                        label: notification.title,
                        css_name: 'notification-app-name',
                        xalign: 0,
                    },
                    Gtk.Label {
                        label: notification.body,
                        css_name: 'notification-body',
                        max_width_chars: 50,
                        xalign: 0,
                    }
                ]
            },
            Gtk.Label {
                label: new Date().toLocaleTimeString(),
                css_name: 'notification-time',
            },
        ],
    };
}

// Main Notifications Widget
function AlppinNotifications() {
    return Gtk.Box {
        css_name: 'notifications',
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 8,
        children: [
            Gtk.Box {
                orientation: Gtk.Orientation.HORIZONTAL,
                spacing: 8,
                children: [
                    Gtk.Label {
                        label: 'Notificaciones',
                        css_name: 'qstr-title',
                    },
                    Gtk.Box { hexexpand: true },
                    Gtk.Button {
                        label: dndEnabled.getValue() ? '󰂚 DND' : '',
                        on_click: toggleDND,
                    },
                    Gtk.Button {
                        label: '',
                        tooltip_text: 'Limpiar todo',
                        on_click: clearAll,
                    },
                ],
            },
            // Notifications list
            Gtk.ScrolledWindow {
                overlay_scrollbar: false,
                hexpand: true,
                children: [
                    Gtk.Box {
                        orientation: Gtk.Orientation.VERTICAL,
                        spacing: 4,
                        children: notifications.getValue().map(n => NotificationItem({ notification: n })),
                    }
                ]
            },
        ],
    };
}

module.exports = { AlppinNotifications, addNotification, clearAll, toggleDND };