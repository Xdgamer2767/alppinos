# AlppinOS Theming Guide

## Overview

AlppinOS uses a cohesive design system inspired by macOS, with support for:
- **GTK4/libadwaita** (Settings, OOBE, GTK apps)
- **AGS/GTK4** (Dock, Bar, Notifications, Widgets)
- **gtklock** (Lock screen)
- **SDDM/QML** (Login screen)
- **Qt6/KDE** (Qt applications via qt6ct)
- **GRUB** (Boot menu)
- **Plymouth** (Boot splash)

---

## Design System

### Color Palette

```scss
// Primary Colors (macOS System Colors)
$blue: #007AFF;       // Primary actions, links, focus
$green: #30D158;      // Success, online status
$red: #FF453A;        // Error, destructive actions
$orange: #FF9F0A;     // Warning, charging
$purple: #BF5AF2;     // Accent
$pink: #FF2D55;       // Accent
$teal: #5AC8FA;       // Accent
$yellow: #FFCC00;     // Accent

// Surfaces (Dark Mode)
$surface: #1D1D1F;           // Base background
$surface-elevated: #2C2C2E;  // Cards, panels, dock
$surface-hover: #38383A;     // Hover states
$surface-pressed: #48484A;   // Active/pressed states

// Text
$text-primary: #FFFFFF;                      // Primary text
$text-secondary: rgba(235, 235, 245, 0.6);   // Secondary text
$text-tertiary: rgba(235, 235, 245, 0.3);    // Disabled/placeholder
$text-inverse: #1D1D1F;                      // Text on primary

// Borders
$border: #38383A;        // Default borders
$border-focus: #007AFF;  // Focused borders
$border-error: #FF453A;  // Error borders

// Effects
$shadow: rgba(0, 0, 0, 0.4);
$shadow-strong: rgba(0, 0, 0, 0.6);
$overlay: rgba(0, 0, 0, 0.5);

// Glass/Blur
$glass-bg: rgba(29, 29, 31, 0.72);
$glass-bg-strong: rgba(29, 29, 31, 0.85);
$glass-bg-ultra: rgba(29, 29, 31, 0.95);
$glass-border: rgba(56, 56, 58, 0.5);
```

### Typography

```scss
// Font Families
$font-family: 'Inter', 'SF Pro Display', 'Noto Sans', sans-serif;
$font-mono: 'JetBrains Mono', 'SF Mono', monospace;

// Sizes
$size-xs: 11px;
$size-sm: 12px;
$size-md: 14px;
$size-lg: 16px;
$size-xl: 18px;
$size-2xl: 20px;
$size-3xl: 24px;
$size-4xl: 28px;
$size-5xl: 36px;
$size-display: 96px;  // Lock screen clock

// Weights
$weight-light: 300;
$weight-normal: 400;
$weight-medium: 500;
$weight-semibold: 600;
$weight-bold: 700;
```

### Spacing Scale

```scss
$space-0: 0;
$space-xs: 4px;
$space-sm: 8px;
$space-md: 12px;
$space-lg: 16px;
$space-xl: 24px;
$space-xxl: 32px;
$space-xxxl: 48px;
$space-xxxxl: 64px;
```

### Border Radius

```scss
$radius-none: 0;
$radius-sm: 8px;
$radius-md: 12px;
$radius-lg: 16px;
$radius-xl: 20px;
$radius-xxl: 24px;
$radius-full: 100px;
$radius-pill: 1000px;
```

### Blur Values

```scss
$blur-none: 0;
$blur-sm: 4px;
$blur-md: 8px;
$blur-lg: 12px;
$blur-xl: 20px;
$blur-2xl: 40px;
```

### Transitions

```scss
$transition-fast: 150ms ease-out;
$transition-normal: 250ms ease-out;
$transition-slow: 350ms ease-out;
$transition-spring: 400ms cubic-bezier(0.34, 1.56, 0.64, 1);
$transition-bounce: 500ms cubic-bezier(0.68, -0.55, 0.265, 1.55);
```

### Shadows

```scss
$shadow-xs: 0 1px 2px rgba(0, 0, 0, 0.1);
$shadow-sm: 0 2px 8px rgba(0, 0, 0, 0.2);
$shadow-md: 0 4px 16px rgba(0, 0, 0, 0.3);
$shadow-lg: 0 8px 32px rgba(0, 0, 0, 0.4);
$shadow-xl: 0 16px 64px rgba(0, 0, 0, 0.5);
$shadow-inner: inset 0 2px 4px rgba(0, 0, 0, 0.2);
$shadow-focus: 0 0 0 3px rgba(0, 122, 255, 0.3);
```

---

## Creating a GTK Theme

### Theme Structure
```
MyTheme/
├── gtk-4.0/
│   ├── gtk.css
│   ├── gtk-dark.css
│   └── assets/
├── gtk-3.0/
│   ├── gtk.css
│   ├── gtk-dark.css
│   └── assets/
├── index.theme
└── metacity-1/ (optional)
```

### Base `gtk.css` Template
```css
/* MyTheme - GTK4 Theme */

@import url('https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700&display=swap');

/* Colors */
@define-color bg_color #1D1D1F;
@define-color fg_color #FFFFFF;
@define-color base_color #2C2C2E;
@define-color text_color #FFFFFF;
@define-color selected_bg_color #007AFF;
@define-color selected_fg_color #FFFFFF;
@define-color tooltip_bg_color #2C2C2E;
@define-color tooltip_fg_color #FFFFFF;
@define-color border_color #38383A;
@define-color focus_color #007AFF;

/* Base */
* {
    font-family: "Inter", "SF Pro Display", "Noto Sans", sans-serif;
    font-size: 14px;
    color: @fg_color;
    background-color: @bg_color;
    border-color: @border_color;
    transition: all 150ms ease-out;
}

/* Windows */
window {
    background-color: @bg_color;
}

window.csd {
    background-color: @bg_color;
}

/* Headerbar */
headerbar {
    background-color: @base_color;
    border-bottom: 1px solid @border_color;
    color: @fg_color;
    padding: 8px 12px;
}

headerbar button {
    background-color: transparent;
    color: @fg_color;
    border-radius: 100px;
    padding: 6px;
    margin: 0 2px;
}

headerbar button:hover {
    background-color: @surface-hover;
}

headerbar button:active {
    background-color: @surface-pressed;
}

/* Buttons */
button {
    background-color: @base_color;
    color: @fg_color;
    border: 1px solid @border_color;
    border-radius: 12px;
    padding: 8px 16px;
    font-weight: 500;
    transition: all 150ms ease-out;
}

button:hover {
    background-color: @surface-hover;
    border-color: @focus_color;
}

button:active {
    background-color: @surface-pressed;
}

button:focus {
    outline: 2px solid @focus_color;
    outline-offset: 2px;
}

button.suggested-action {
    background-color: @selected_bg_color;
    border-color: @selected_bg_color;
    color: @selected_fg_color;
}

button.suggested-action:hover {
    background-color: #0056CC;
    border-color: #0056CC;
}

button.destructive-action {
    background-color: @error_color;
    border-color: @error_color;
    color: #FFFFFF;
}

button.flat {
    background-color: transparent;
    border-color: transparent;
}

button.flat:hover {
    background-color: @surface-hover;
}

/* Entries */
entry,
textview,
spinbutton,
combobox {
    background-color: @bg_color;
    color: @fg_color;
    border: 1px solid @border_color;
    border-radius: 8px;
    padding: 8px 12px;
    transition: all 150ms ease-out;
}

entry:focus,
textview:focus,
spinbutton:focus,
combobox:focus {
    border-color: @focus_color;
    box-shadow: 0 0 0 3px rgba(0, 122, 255, 0.3);
}

entry:hover:not(:focus) {
    border-color: @surface-hover;
}

/* Scrollbar */
scrollbar {
    min-width: 8px;
    min-height: 8px;
}

scrollbar slider {
    background-color: @border_color;
    border-radius: 100px;
    margin: 4px;
    min-width: 8px;
    min-height: 8px;
}

scrollbar slider:hover {
    background-color: @surface-hover;
}

scrollbar slider:active {
    background-color: @focus_color;
}

scrollbar trough {
    background-color: transparent;
    border-radius: 100px;
}

/* Sidebar */
sidebar {
    background-color: @base_color;
    border-right: 1px solid @border_color;
}

/* List/Tree */
list, tree {
    background-color: @bg_color;
    color: @fg_color;
}

list row:hover,
tree row:hover {
    background-color: @surface-hover;
}

list row:selected,
tree row:selected {
    background-color: @selected_bg_color;
    color: @selected_fg_color;
}

/* Separator */
separator {
    background-color: @border_color;
    min-height: 1px;
    min-width: 1px;
}

/* Tooltip */
tooltip {
    background-color: @tooltip_bg_color;
    color: @tooltip_fg_color;
    border-radius: 8px;
    padding: 8px 12px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);
}

/* Popover */
popover {
    background-color: @base_color;
    border: 1px solid @border_color;
    border-radius: 16px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);
}

/* Menu */
menu {
    background-color: @base_color;
    border: 1px solid @border_color;
    border-radius: 12px;
}

menu > section > menuitem {
    padding: 8px 16px;
    border-radius: 8px;
    margin: 4px 8px;
}

menu > section > menuitem:hover {
    background-color: @surface-hover;
}

menu > section > menuitem:selected {
    background-color: @selected_bg_color;
    color: @selected_fg_color;
}

/* Notebook/Tabs */
notebook {
    background-color: @bg_color;
}

notebook > header {
    background-color: @base_color;
    border-bottom: 1px solid @border_color;
}

notebook tab {
    background-color: transparent;
    color: @text_secondary;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 8px 16px;
    font-weight: 500;
}

notebook tab:hover {
    color: @fg_color;
}

notebook tab:selected {
    color: @selected_bg_color;
    border-bottom-color: @selected_bg_color;
}

/* Switch */
switch {
    border-radius: 100px;
}

switch slider {
    min-width: 40px;
    min-height: 24px;
    border-radius: 100px;
    background-color: @border_color;
}

switch:checked slider {
    background-color: @selected_bg_color;
}

/* Scale/Slider */
scale {
    color: @fg_color;
}

scale slider {
    min-width: 16px;
    min-height: 16px;
    border-radius: 100px;
    background-color: @selected_bg_color;
}

scale trough {
    min-height: 6px;
    border-radius: 100px;
    background-color: @border_color;
}

scale progress {
    background-color: @selected_bg_color;
    border-radius: 100px;
}

/* Check/Radio */
check, radio {
    min-width: 20px;
    min-height: 20px;
    border-radius: 4px;
    border: 2px solid @border_color;
    background-color: @bg_color;
}

check:checked, radio:checked {
    border-color: @selected_bg_color;
    background-color: @selected_bg_color;
}

check:focus, radio:focus {
    box-shadow: 0 0 0 3px rgba(0, 122, 255, 0.3);
}
```

### `index.theme` Template
```ini
[Desktop Entry]
Type=X-GNOME-Metatheme
Name=MyTheme
Comment=A custom theme for AlppinOS
Encoding=UTF-8

[X-GNOME-Metatheme]
GtkTheme=MyTheme
IconTheme=Papirus-Dark
CursorTheme=Bibata-Modern-Classic
MetacityTheme=MyTheme
```

---

## Creating an AGS Theme

### Theme Structure
```
MyAGSTheme/
├── config.jsonc
├── style.scss
├── bar/
├── dock/
├── notifications/
├── osd/
├── quicksettings/
├── launcher/
├── widgets/
└── powermenu/
```

### Key Customization Points

1. **Colors**: Modify the `style.colors` section in `config.jsonc`
2. **Spacing**: Adjust `style.spacing` values
3. **Border Radius**: Modify `style.border_radius`
4. **Fonts**: Change `style.fonts.family`
5. **Blur**: Adjust `style.blur` values
6. **Component Layout**: Modify individual component configs

### Example: Minimal Theme
```jsonc
// config.jsonc - Minimal variant
{
    "bar": {
        "height": 36,
        "margin": [4, 8, 0, 8],
        "background": "rgba(0, 0, 0, 0.5)",
        "blur": false
    },
    "dock": {
        "size": 48,
        "magnification": false,
        "background": "rgba(0, 0, 0, 0.6)"
    },
    "style": {
        "colors": {
            "surface": "#000000",
            "surface-elevated": "#1A1A1A",
            "primary": "#007AFF"
        }
    }
}
```

---

## Creating a gtklock Theme

### Theme Files
```
MyLockTheme/
├── gtklock.toml
├── gtklock.css
└── assets/
    ├── background.jpg
    └── avatar.png
```

### Key CSS Classes to Customize
```css
/* Main container */
#main-box { ... }

/* Clock */
#clock { font-size: 96px; font-weight: 200; }
#date { font-size: 18px; }

/* User info */
#avatar { ... }
#username { font-size: 20px; }
#realname { font-size: 14px; }

/* Password entry */
#password-entry { 
    font-size: 28px; 
    letter-spacing: 16px;
    font-family: "JetBrains Mono";
}

/* Battery, media, hints */
#battery { ... }
#media-controls { ... }
#hint { ... }
```

---

## Creating an SDDM Theme

### Theme Structure
```
MySDDMTheme/
├── theme.conf
├── Main.qml
├── Background.qml
├── Components/
│   ├── UserItem.qml
│   ├── PasswordField.qml
│   ├── SessionButton.qml
│   └── PowerButton.qml
└── assets/
    ├── background.jpg
    ├── avatar.png
    ├── session.svg
    ├── language.svg
    ├── accessibility.svg
    ├── sleep.svg
    ├── restart.svg
    └── shutdown.svg
```

### `theme.conf` Template
```ini
[Theme]
Name=MySDDMTheme
Author=Your Name
Version=1.0
Website=https://example.com
Description=Custom SDDM theme
License=MIT

[General]
Type=script
Main=Main.qml
ConfigFile=theme.conf
```

---

## Creating a GRUB Theme

### Theme Structure
```
MyGRUBTheme/
├── theme.txt
├── background.png
├── select.png
├── border.png
├── font.pf2
└── icons/
    ├── linux.png
    ├── windows.png
    └── uefi.png
```

### `theme.txt` Template
```txt
# My GRUB Theme

# Colors
+ text_color: "#FFFFFF"
+ selected_text_color: "#007AFF"
+ terminal_text_color: "#EBEBF5"
+ terminal_background_color: "#1D1D1F"

# Fonts
+ title-font: "Inter Bold 48"
+ item-font: "Inter Regular 24"
+ selected-item-font: "Inter Medium 24"
+ terminal-font: "JetBrains Mono Regular 14"

# Layout
+ title-text: "AlppinOS"
+ title-color: "#FFFFFF"
+ title-align: "center"
+ title-visible: true

# Boot menu
+ boot_menu_left: 10%
+ boot_menu_top: 30%
+ boot_menu_width: 80%
+ boot_menu_height: 60%
+ item_height: 48
+ item_padding: 16
+ item_spacing: 12
+ item_icon_space: 16

# Colors
+ item_color: "#EBEBF5"
+ selected_item_color: "#007AFF"
+ item_border_color: "#38383A"
+ selected_item_border_color: "#007AFF"

# Background
+ background_image: "background.png"
+ background_scale: "stretch"

# Borders
+ border_image: "border.png"
+ border_width: 2
+ border_color: "#38383A"

# Progress bar
+ progress_bar_left: 10%
+ progress_bar_top: 95%
+ progress_bar_width: 80%
+ progress_bar_height: 4
+ progress_bar_border_color: "#38383A"
+ progress_bar_color: "#007AFF"
+ progress_bar_background_color: "#1D1D1F"
```

---

## Creating an Icon Theme

### Theme Structure
```
MyIconTheme/
├── index.theme
├── scalable/
│   ├── apps/
│   ├── actions/
│   ├── devices/
│   ├── mimetypes/
│   └── places/
├── 16x16/
├── 24x24/
├── 32x32/
├── 48x48/
├── 64x64/
└── 128x128/
```

### `index.theme` Template
```ini
[Icon Theme]
Name=MyIconTheme
Comment=Custom icon theme for AlppinOS
Example=folder
Inherits=Papirus-Dark,Adwaita,hicolor
Directories=scalable/apps,scalable/actions,scalable/devices,scalable/mimetypes,scalable/places

[scalable/apps]
Size=48
Context=Applications
Type=Scalable
MinSize=16
MaxSize=256

[scalable/actions]
Size=24
Context=Actions
Type=Scalable
MinSize=16
MaxSize=64

[scalable/devices]
Size=48
Context=Devices
Type=Scalable

[scalable/mimetypes]
Size=48
Context=MimeTypes
Type=Scalable

[scalable/places]
Size=48
Context=Places
Type=Scalable
```

---

## Creating a Cursor Theme

### Theme Structure
```
MyCursorTheme/
├── cursors/
│   ├── default
│   ├── pointer
│   ├── text
│   ├── wait
│   ├── progress
│   ├── crosshair
│   ├── move
│   ├── e-resize
│   ├── ne-resize
│   ├── nw-resize
│   ├── n-resize
│   ├── se-resize
│   ├── sw-resize
│   ├── s-resize
│   ├── w-resize
│   ├── ew-resize
│   ├── ns-resize
│   ├── nesw-resize
│   ├── nwse-resize
│   ├── col-resize
│   ├── row-resize
│   ├── not-allowed
│   ├── grab
│   ├── grabbing
│   ├── help
│   └── context-menu
├── index.theme
└── cursor.theme
```

### Build with `xcursorgen`
```bash
# Create .in files for each cursor
xcursorgen cursor.in cursors/default
xcursorgen pointer.in cursors/pointer
# ... etc

# Create theme
mkdir -p MyCursorTheme/cursors
cp cursors/* MyCursorTheme/cursors/
```

---

## Installing Themes

### System-wide (for all users)
```bash
# GTK theme
sudo cp -r MyTheme /usr/share/themes/

# Icon theme
sudo cp -r MyIconTheme /usr/share/icons/

# Cursor theme
sudo cp -r MyCursorTheme /usr/share/icons/

# AGS theme
sudo cp -r MyAGSTheme /usr/share/alppinos/ags/themes/

# gtklock theme
sudo cp -r MyLockTheme /usr/share/alppinos/lockscreen/themes/

# SDDM theme
sudo cp -r MySDDMTheme /usr/share/sddm/themes/

# GRUB theme
sudo cp -r MyGRUBTheme /usr/share/grub/themes/
sudo update-grub
```

### User-specific
```bash
# GTK theme
cp -r MyTheme ~/.local/share/themes/

# Icon theme
cp -r MyIconTheme ~/.local/share/icons/

# Cursor theme
cp -r MyCursorTheme ~/.local/share/icons/

# AGS theme
cp -r MyAGSTheme ~/.config/ags/themes/

# gtklock theme
cp -r MyLockTheme ~/.config/gtklock/themes/
```

---

## Theme Switching

### Via Settings App
1. Open **Settings** → **Appearance**
2. Select theme from dropdown
3. Changes apply immediately

### Via Command Line
```bash
# GTK
gsettings set org.gnome.desktop.interface gtk-theme "MyTheme"
gsettings set org.gnome.desktop.interface icon-theme "MyIconTheme"
gsettings set org.gnome.desktop.interface cursor-theme "MyCursorTheme"

# AGS
ags -q && AGS_THEME=MyAGSTheme ags

# gtklock
cp ~/.config/gtklock/themes/MyLockTheme/* ~/.config/gtklock/

# SDDM (system-wide)
sudo sed -i 's/Current=.*/Current=MySDDMTheme/' /etc/sddm.conf.d/alppinos.conf

# GRUB
sudo sed -i 's|GRUB_THEME=.*|GRUB_THEME="/usr/share/grub/themes/MyGRUBTheme/theme.txt"|' /etc/default/grub
sudo update-grub
```

---

## Testing Themes

### GTK Theme Preview
```bash
# GTK4
gtk4-demo

# GTK3
gtk3-demo

# Specific app with theme
GTK_THEME=MyTheme gnome-calculator
```

### AGS Theme Preview
```bash
# Test without replacing current
AGS_CONFIG_DIR=./MyAGSTheme ags
```

### gtklock Theme Preview
```bash
gtklock --config ./MyLockTheme/gtklock.toml --css ./MyLockTheme/gtklock.css
```

### SDDM Theme Preview
```bash
sddm-greeter --test-mode --theme ./MySDDMTheme
```

### GRUB Theme Preview
```bash
grub2-theme-preview ./MyGRUBTheme/theme.txt
```

---

## Sharing Themes

### Package as .deb
```bash
# Create package structure
mkdir -p mytheme-gtk/usr/share/themes/MyTheme
cp -r MyTheme/* mytheme-gtk/usr/share/themes/MyTheme/

# Create DEBIAN/control
mkdir -p mytheme-gtk/DEBIAN
cat > mytheme-gtk/DEBIAN/control <<EOF
Package: alppinos-theme-mytheme-gtk
Version: 1.0.0
Architecture: all
Maintainer: Your Name <you@example.com>
Description: MyTheme GTK theme for AlppinOS
EOF

# Build
dpkg-deb --build mytheme-gtk
```

### Submit to AlppinOS
1. Fork AlppinOS repository
2. Add theme to `branding/` directory
3. Create pull request with screenshots

---

## Resources

- **GTK Theming**: https://docs.gtk.org/gtk4/css-overview.html
- **libadwaita Styling**: https://gnome.pages.gitlab.gnome.org/libadwaita/styling.html
- **AGS Styling**: https://aylur.github.io/ags/styling.html
- **SDDM Theming**: https://github.com/sddm/sddm/wiki/Theming
- **GRUB Theming**: https://www.gnu.org/software/grub/manual/grub/html_node/Theme-file-format.html
- **Icon Theme Spec**: https://specifications.freedesktop.org/icon-theme-spec/
- **Cursor Theme Spec**: https://specifications.freedesktop.org/cursor-spec/