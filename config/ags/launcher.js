// AlppinOS App Launcher - Spotlight Style
const { Gtk, Gio } = imports.gi;
const { Variable, useState, useEffect } = Ags.utils;
const App = Ags.Application;

// Estado del buscador
const searchQuery = Variable('');
const selectedIndex = Variable(0);
const categories = Variable([
    { name: 'Aplicaciones', icon: 'applications-menu', query: 'type:application', active: true },
    { name: 'Configuración', icon: 'preferences-system', query: 'type:settings', active: false },
    { name: 'Archivos', icon: 'folder', query: 'type:file', active: false },
    { name: 'Comandos', icon: 'system-run', query: 'type:command', active: false },
]);

// Resultados
const results = Variable([]);
const allApplications = Variable([]);

// Cargar aplicaciones
Util.spawn('gtk-launch --list 2>/dev/null || (ls /usr/share/applications/*.desktop 2>/dev/null | head -50)')
    .then(output => {
        const apps = output.split('\n')
            .filter(line => line.trim())
            .map(file => {
                const name = Gio.File.new_for_path(file).get_basename().replace('.desktop', '');
                return {
                    name: name,
                    file: file,
                    category: 'application'
                };
            });
        allApplications.setValue(apps);
    });

// Frecuentemente usados (más recientes)
const recentApps = Variable([]);

// Buscar aplicaciones
function searchApplications(query) {
    if (!query) {
        results.setValue([]);
        return;
    }

    const filtered = allApplications.getValue()
        .filter(app => {
            // Filtrar por categoría activa
            const activeCategory = categories.getValue().find(c => c.active);
            if (activeCategory && activeCategory.query) {
                // Filtrar por tipo
                if (activeCategory.query.startsWith('type:')) {
                    return app.name.toLowerCase().includes(query.toLowerCase()) ||
                           app.name.toLowerCase().includes(query.toLowerCase().split(' ')[1]);
                }
            }
            return app.name.toLowerCase().includes(query.toLowerCase());
        })
        .slice(0, 10);

    results.setValue(filtered);
}

// Ejecutar aplicación
function launchApplication(app) {
    if (app.file) {
        Util.spawn(`gtk-launch ${Gio.File.new_for_path(app.file).get_basename().replace('.desktop', '')}`);
    } else if (app.name) {
        Util.spawn(`gtk-launch ${app.name}`);
    }
}

// Switch category
function switchCategory(index) {
    const newCategories = categories.getValue().map((c, i) => ({
        ...c,
        active: i === index
    }));
    categories.setValue(newCategories);
    searchApplications(searchQuery.getValue());
}

// Search Input
function SearchInput() {
    return Gtk.Entry {
        placeholder_text: 'Buscar aplicaciones, archivos, configuraciones...',
        text: searchQuery.bind().value,
        on_change: () => {
            selectedIndex.setValue(0);
            searchApplications(searchQuery.getValue());
        },
        css_name: 'launcher-search',
    };
}

// Category Tabs
function CategoryTabs() {
    return Gtk.Box {
        css_name: 'launcher-categories',
        spacing: 8,
        children: categories.bind().value.map((category, index) => {
            return Gtk.Label {
                label: category.name,
                icon_name: category.icon,
                css_name: 'launcher-category',
                class: { 'active': category.active },
                on_click: () => switchCategory(index),
            };
        })
    };
}

// Result Item
function ResultItem({ result, index }) {
    const [selected, setSelected] = useState(index === selectedIndex.getValue());

    return Gtk.Box {
        css_name: 'launcher-result',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 12,
        children: [
            Gtk.Image {
                icon_size: 32,
                icon_name: result.icon || 'applications-other',
            },
            Gtk.Box {
                orientation: Gtk.Orientation.VERTICAL,
                hexexpand: true,
                spacing: 2,
                children: [
                    Gtk.Label {
                        label: result.name,
                        css_name: 'result-name',
                    },
                    Gtk.Label {
                        label: result.description || '',
                        css_name: 'result-description',
                    }
                ]
            }
        ],
        style_class: { 'selected': selected },
        on_click: () => launchApplication(result),
        on_enter_notify_event: () => {
            setSelected(true);
            return true;
        },
        on_leave_notify_event: () => {
            return true;
        },
    };
}

// Results List
function ResultsList() {
    return Gtk.Box {
        css_name: 'launcher-results',
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 4,
        children: results.bind().value.map((result, index) => {
            return ResultItem({ result, index });
        })
    };
}

// Main Launcher
function AlppinLauncher() {
    return Gtk.Box {
        css_name: 'launcher',
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 16,
        children: [
            Gtk.Label {
                label: '🔍',
                css_name: 'launcher-logo',
            },
            SearchInput(),
            CategoryTabs(),
            ResultsList(),
            Gtk.Box {
                orientation: Gtk.Orientation.HORIZONTAL,
                spacing: 8,
                children: [
                    Gtk.Button {
                        label: 'Cancelar',
                        on_activate: () => {
                            App.set_overlay_child(-1, null);
                        },
                    },
                    Gtk.Button {
                        label: 'Buscar',
                        on_activate: () => {
                            // Acción de búsqueda
                        },
                    }
                ]
            }
        ]
    };
}

// Keyboard shortcuts
App.register_jsonc('/shared/config.jsonc')
    .add_startup((app) => {
        // Abrir/l cerrar launcher
        app.connect_keybind('launcher', () => {
            if (App.get_overlay_child(0) === null) {
                // Crear y mostrar launcher
                const launcher = new Gtk.Window {
                    type: Gtk.WindowType.ABOVE,
                    skip_taskbar_hint: true,
                    focus_on_click: false,
                    children: [AlppinLauncher()],
                };
                App.set_overlay_child(0, launcher);
            } else {
                App.set_overlay_child(-1, null);
            }
        });

        // Navegación con teclas
        app.connect_keybind('up', () => {
            if (results.getValue().length > 0) {
                selectedIndex.setValue(
                    selectedIndex.getValue() > 0
                        ? selectedIndex.getValue() - 1
                        : results.getValue().length - 1
                );
            }
        });

        app.connect_keybind('down', () => {
            if (results.getValue().length > 0) {
                selectedIndex.setValue(
                    selectedIndex.getValue() < results.getValue().length - 1
                        ? selectedIndex.getValue() + 1
                        : 0
                );
            }
        });

        app.connect_keybind('return', () => {
            if (results.getValue().length > 0) {
                launchApplication(results.getValue()[selectedIndex.getValue()]);
            }
        });

        app.connect_keybind('escape', () => {
            App.set_overlay_child(-1, null);
        });
    });