# AlppinOS Configuration Reference

## Overview

AlppinOS uses a layered configuration system:
1. **System defaults** in `/usr/share/alppinos/` (managed by packages)
2. **User overrides** in `~/.config/` (managed by user)
3. **Settings app** provides GUI for common configurations

---

## Hyprland Configuration

### Config File Location
- **System**: `/usr/share/hyprland/hyprland.conf`
- **User**: `~/.config/hypr/hyprland.conf`

### Key Sections

#### Monitor Configuration
```ini
monitor=,preferred,auto,auto
monitor=eDP-1,1920x1080@60,0x0,1
monitor=HDMI-A-1,2560x1440@144,1920x0,1
```

#### Input
```ini
input {
    kb_layout = us,es
    kb_variant = ,dvorak
    kb_options = caps:escape,grp:alt_shift_toggle
    follow_mouse = 1
    touchpad {
        natural_scroll = true
        tap-to-click = true
    }
    sensitivity = 0
}
```

#### Gaps & Borders
```ini
general {
    gaps_in = 6
    gaps_out = 12
    border_size = 2
    col.active_border = rgba(007AFFff) rgba(30D158ff) 45deg
    col.inactive_border = rgba(38383Aff)
}
```

#### Decoration (Blur & Shadows)
```ini
decoration {
    rounding = 12
    blur {
        enabled = true
        size = 8
        passes = 3
        new_optimizations = true
    }
    drop_shadow = true
    shadow_range = 20
    shadow_render_power = 3
    col.shadow = rgba(00000099)
}
```

#### Animations
```ini
animations {
    enabled = true
    bezier = easeOutExpo, 0.19, 1, 0.22, 1
    animation = windows, 1, 8, easeOutExpo
    animation = workspaces, 1, 6, easeOutExpo
}
```

#### Window Rules (v2)
```ini
# Float specific apps
windowrulev2 = float, class:^(pavucontrol|blueman-manager)$
windowrulev2 = float, title:^(Picture-in-Picture)$

# Opacity
windowrulev2 = opacity 0.95, class:^(foot|kitty)$

# Workspace assignment
windowrulev2 = workspace 2, class:^(firefox|Firefox)$
```

#### Keybindings
```ini
$mainMod = SUPER

# Terminal
bind = $mainMod, Return, exec, kitty

# App Launcher
bind = $mainMod, Space, exec, ags -l launcher

# Window management
bind = $mainMod, Q, killactive,
bind = $mainMod, F, fullscreen,
bind = $mainMod, V, togglefloating,

# Workspaces
bind = $mainMod, 1, workspace, 1
bind = $mainMod $shiftMod, 1, movetoworkspace, 1

# Media keys
bind = , XF86AudioRaiseVolume, exec, wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%+
```

---

## AGS (Aylur's GTK Shell) Configuration

### Config File Location
- **System**: `/usr/share/alppinos/ags/config.jsonc`
- **User**: `~/.config/ags/config.jsonc`

### Style File Location
- **System**: `/usr/share/alppinos/ags/style.scss`
- **User**: `~/.config/ags/style.scss`

### Structure
```jsonc
{
    "bar": { /* Top bar config */ },
    "dock": { /* Bottom dock config */ },
    "notifications": { /* Notification center */ },
    "osd": { /* On-screen display */ },
    "quicksettings": { /* Quick settings panel */ },
    "launcher": { /* App launcher */ },
    "widgets": { /* Weather, calendar, system monitor */ },
    "powermenu": { /* Power menu */ },
    "style": { /* SCSS variables */ }
}
```

### Key Customizations

#### Dock
```jsonc
"dock": {
    "enabled": true,
    "size": 64,
    "magnification": true,
    "magnification_factor": 1.8,
    "apps": [
        { "desktop": "org.mozilla.firefox.desktop", "pinned": true }
    ]
}
```

#### Bar Modules
```jsonc
"bar": {
    "modules": {
        "left": ["workspaces", "window_title"],
        "center": ["clock"],
        "right": ["systray", "audio", "network", "bluetooth", "battery", "power"]
    }
}
```

---

## gtklock Configuration

### Config File Location
- **System**: `/usr/share/alppinos/lockscreen/gtklock.toml`
- **User**: `~/.config/gtklock/gtklock.toml`

### Style File Location
- **System**: `/usr/share/alppinos/lockscreen/gtklock.css`
- **User**: `~/.config/gtklock/gtklock.css`

### Key Options
```toml
[clock]
format = "%H:%M"
date_format = "%A, %d %B %Y"

[background]
type = "image"
path = "/usr/share/alppinos/wallpapers/lockscreen.jpg"
blur = 30
opacity = 0.8

[layout]
main_spacing = 24
main_padding = [48, 64]
```

---

## SDDM Theme

### Theme Location
- **System**: `/usr/share/sddm/themes/alppinos/`

### Configuration
```ini
# /etc/sddm.conf.d/alppinos.conf
[Autologin]
User=youruser
Session=hyprland

[Theme]
Current=alppinos
```

---

## Environment Variables

### System-wide: `/etc/environment.d/90-alppinos.conf`
```ini
XDG_CURRENT_DESKTOP=Hyprland
QT_QPA_PLATFORM=wayland
GDK_BACKEND=wayland
MOZ_ENABLE_WAYLAND=1
```

### User: `~/.config/environment.d/`

---

## GTK Theme

### Settings: `~/.config/gtk-4.0/settings.ini`
```ini
[Settings]
gtk-theme-name=Adwaita:dark
gtk-icon-theme-name=Papirus-Dark
gtk-font-name=Inter 10
gtk-cursor-theme-name=Bibata-Modern-Classic
gtk-application-prefer-dark-theme=true
```

---

## Qt Theme (qt6ct)

### Config: `~/.config/qt6ct/qt6ct.conf`
```ini
[Appearance]
style=adwaita-dark
color_scheme_path=/usr/share/alppinos/qt6ct/colors/alppinos.conf
icon_theme=Papirus-Dark
font="Inter,10,-1,5,50,0,0,0,0,0"
```

---

## NetworkManager

### Config: `/etc/NetworkManager/conf.d/20-alppinos.conf`
```ini
[main]
dhcp=internal
dns=systemd-resolved

[device]
wifi.scan-rand-mac-address=yes
```

---

## PipeWire / WirePlumber

### PipeWire: `/etc/pipewire/pipewire.conf.d/99-alppinos.conf`
```ini
context.properties = {
    default.clock.rate = 48000
    default.clock.quantum = 1024
}
```

### WirePlumber: `/etc/wireplumber/wireplumber.conf.d/50-alppinos.lua`
```lua
wireplumber.components = {
    { name = "libwireplumber-module-lua-scripting" },
    { name = "libwireplumber-module-session-policy" },
    ...
}
```

---

## Bluetooth

### Config: `/etc/bluetooth/main.conf`
```ini
[General]
AutoEnable = true
Privacy = device

[Policy]
AutoEnable = true
ReconnectAttempts = 7
```

---

## User Directories

### Config: `~/.config/user-dirs.dirs`
```ini
XDG_DESKTOP_DIR="$HOME/Desktop"
XDG_DOWNLOAD_DIR="$HOME/Downloads"
XDG_TEMPLATES_DIR="$HOME/Templates"
XDG_PUBLICSHARE_DIR="$HOME/Public"
XDG_DOCUMENTS_DIR="$HOME/Documents"
XDG_MUSIC_DIR="$HOME/Music"
XDG_PICTURES_DIR="$HOME/Pictures"
XDG_VIDEOS_DIR="$HOME/Videos"
```

---

## Flatpak

### Add Flathub
```bash
flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
```

### Manage Permissions
```bash
# List permissions
flatpak permission-show

# Set permission
flatpak permission-set screenshot screenshot pictures flatpak org.example.App yes
```

---

## Systemd Services

### User Services
```bash
# List user services
systemctl --user list-units

# Enable service
systemctl --user enable --now my-service.service
```

### Common Services
| Service | Description |
|---------|-------------|
| `pipewire` | Audio server |
| `wireplumber` | Session manager |
| `sddm` | Display manager |
| `NetworkManager` | Network management |
| `bluetooth` | Bluetooth stack |
| `fwupd` | Firmware updates |

---

## Backup & Restore

### Backup User Config
```bash
tar -czf alppinos-config-backup.tar.gz \
    ~/.config/hypr \
    ~/.config/ags \
    ~/.config/gtk-4.0 \
    ~/.config/gtk-3.0 \
    ~/.config/kitty \
    ~/.config/gtklock \
    ~/.config/environment.d \
    ~/.config/qt6ct
```

### Restore
```bash
tar -xzf alppinos-config-backup.tar.gz -C ~/
```

---

## Troubleshooting Config

### Reload Hyprland Config
```bash
hyprctl reload
```

### Reload AGS
```bash
ags -q && ags
```

### Test gtklock
```bash
gtklock --debug
```

### Test SDDM Theme
```bash
sddm-greeter --test-mode --theme /usr/share/sddm/themes/alppinos
```

### Reset to Defaults
```bash
# Hyprland
rm ~/.config/hypr/hyprland.conf

# AGS
rm -rf ~/.config/ags

# gtklock
rm ~/.config/gtklock/gtklock.toml ~/.config/gtklock/gtklock.css

# Then re-login
```