// AlppinOS App Launcher Widget - Spotlight Style
const { Gtk } = imports.gi;
const { Variable } = Ags.utils;

// Search state
const searchQuery = Variable('');
const selectedIndex = Variable(0);

// Categories
const categories = Variable([
    { name: 'Aplicaciones', icon: 'applications-menu', query: 'type:application', active: true },
    { name: 'Configuración', icon: 'preferences-system', query: 'type:settings', active: false },
    { name: 'Archivos', icon: 'folder', query: 'type:file', active: false },
    { name: 'Comandos', icon: 'system-run', query: 'type:command', active: false },
]);

// All applications
const allApplications = Variable([]);

// Load applications
Util.spawn('gtk-launch --list 2>/dev/null || (ls /usr/share/applications/*.desktop 2>/dev/null | head -50)')
    .then(output => {
        const apps = output.split('\n')
            .filter(line => line.trim())
            .map(file => ({
                name: Gio.File.new_for_path(file).get_basename().replace('.desktop', ''),
                file: file,
                category: 'application'
            }));
        allApplications.setValue(apps);
    });

// Search applications
function searchApplications(query) {
    if (!query) {
        return [];
    }

    return allApplications.getValue()
        .filter(app => {
            const activeCategory = categories.getValue().find(c => c.active);
            if (activeCategory && activeCategory.query) {
                return app.name.toLowerCase().includes(query.toLowerCase());
            }
            return app.name.toLowerCase().includes(query.toLowerCase());
        })
        .slice(0, 10);
}

// Launch application
function launchApplication(app) {
    if (app.file) {
        const basename = Gio.File.new_for_path(app.file).get_basename().replace('.desktop', '');
        Util.spawn(['gtk-launch', basename]);
    }
}

// Switch category
function switchCategory(index) {
    const newCategories = categories.getValue().map((c, i) => ({
        ...c,
        active: i === index
    }));
    categories.setValue(newCategories);
}

// Search Input
function SearchInput() {
    return Gtk.Entry {
        placeholder_text: 'Buscar aplicaciones, archivos, configuraciones...',
        text: searchQuery.getValue(),
        on_change: () => {
            selectedIndex.setValue(0);
        },
        css_name: 'launcher-search',
    };
}

// Category Tabs
function CategoryTabs() {
    return Gtk.Box {
        css_name: 'launcher-categories',
        spacing: 8,
        children: categories.getValue().map((category, index) => Gtk.Label {
            label: category.name,
            icon_name: category.icon,
            css_name: 'launcher-category',
            style_class: category.active ? ['active'] : [],
            on_click: () => switchCategory(index),
        })
    };
}

// Result Item
function ResultItem({ result, index }) {
    const isSelected = index === selectedIndex.getValue();

    return Gtk.Box {
        css_name: 'launcher-result',
        orientation: Gtk.Orientation.HORIZONTAL,
        spacing: 12,
        style_class: isSelected ? ['selected'] : [],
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
        on_click: () => launchApplication(result),
    };
}

// Results List
function ResultsList() {
    const results = searchApplications(searchQuery.getValue());
    return Gtk.Box {
        css_name: 'launcher-results',
        orientation: Gtk.Orientation.VERTICAL,
        spacing: 4,
        children: results.map((result, index) => ResultItem({ result, index })),
    };
}

// Main Launcher Widget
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
                        on_activate: () => App.set_overlay_child(-1, null),
                    },
                    Gtk.Button {
                        label: 'Buscar',
                        on_activate: () => {},
                    }
                ]
            }
        ]
    };
}

module.exports = { AlppinLauncher };