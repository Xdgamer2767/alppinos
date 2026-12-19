// AlppinOS Notifications - macOS Style Sidebar
const { Gtk, Gio } = imports.gi;
const { Variable, useState, useEffect } = Ags.utils;
const App = Ags.Application;

// Estado de notificaciones
const notifications = Variable([]);

// DND Mode
const dndEnabled = Variable(false);

// Cargar notificaciones desde D-Bus
const notificationWatcher = new Gio.DBusWatcher({
    name: 'org.freedesktop.Notifications',
    callbacks: null
});

Util.spawn('dbus-monitor --session "type='method_call',interface='org.freedesktop.Notifications'' 2>/dev/null')
    .connect('output', (stream, data) => {
        try {
            const line = data.toString();
            if (line.includes('Notify')) {
                // Parsear notificación y agregar
                addNotification({
                    app_name: 'System',
                    title: 'Nueva notificación',
                    body: line.substring(0, 100),
                    icon: 'dialog-information',
                    timestamp: new Date(),
                    id: Math.random().toString(36).substr(2, 9)
                });
            }
        } catch (e) {}
    });

// Añadir notificación
function addNotification(notification) {
    const current = notifications.getValue();
    notifications.setValue([
        {
            ...notification,
            id: notification.id || Math.random().toString(36).substr(2, 9)
        },
        ...current.slice(0, 49) // Max 50 notificaciones
    ]);
}

// Limpiar notificaciones
function clearAll() {
    notifications.setValue([]);
}

// Toggle DND
function toggleDND() {
    dndEnabled.setValue(!dndEnabled.getValue());
}

// Notificación Individual
function NotificationItem({ notification }) {
    const [read, setRead] = useState(false);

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
                        xalign: 0,
                        max_width_chars: 50,
                    }
                ]
            },
            Gtk.Label {
                label: notification.timestamp.toLocaleTimeString(),
                css_name: 'notification-time',
            },
        ],
        on_click: () => setRead(true),
        style_class: {
            'urgent': notification.urgent || false,
            'low': read,
        }
    };
}

// Notifications Panel
function AlppinNotifications() {
    const [show, setShow] = useState(false);

    // Toggle visibility
    useEffect(() => {
        App.set_keybinding('notifications', () => {
            setShow(!show.getValue());
        });
    }, []);

    const notificationList = notifications.bind().value;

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
                    Gtk.Box {
                        hexpand: true,
                    },
                    Gtk.Button {
                        label: dndEnabled.bind().value ? '󰂚 DND' : '',
                        on_click: toggleDND,
                    },
                    Gtk.Button {
                        label: '',
                        tooltip_text: 'Limpiar todo',
                        on_click: clearAll,
                    }
                ]
            },

            // Lista de notificaciones
            Gtk.ScrolledWindow {
                overlay_scrollbar: false,
                hexpand: true,
                children: [
                    Gtk.Box {
                        orientation: Gtk.Orientation.VERTICAL,
                        spacing: 4,
                        children: notificationList.map(n => NotificationItem({ notification: n })),
                    }
                ]
            }
        ]
    };
}

// Notification Popup (para notificaciones emergentes)
function NotificationPopup({ notification, onDismiss }) {
    return Gtk.Box {
        css_name: 'notification-popup',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 8,
        children: [
            Gtk.Image {
                icon_size: 48,
                icon_name: notification.icon || 'dialog-information',
            },
            Gtk.Box {
                orientation: Gtk.Orientation.VERTICAL,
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
                        max_width_chars: 20,
                        xalign: 0,
                    }
                ]
            }
        ],
        on_click: onDismiss,
    };
}

App.register_jsonc('/shared/config.jsonc')
    .add_startup((app) => {});