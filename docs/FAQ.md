# AlppinOS FAQ - Frequently Asked Questions

## General

### What is AlppinOS?
AlppinOS is a minimal, highly customizable Linux distribution based on Debian, featuring the Hyprland Wayland compositor, AGS (Aylur's GTK Shell) for a macOS-inspired dock and bar, and a custom GTK4/libadwaita settings application.

### Who is it for?
- Users who want a minimal, beautiful, and configurable Wayland desktop
- Fans of macOS aesthetics on Linux
- Developers and power users who want control over their environment
- Anyone wanting a Debian-based system with modern Wayland defaults

### Is it stable?
AlppinOS tracks Debian Testing (Trixie) by default, which offers newer software than Stable but may have occasional breakage. For production use, consider the Stable-based profile (when available).

### What's the default login?
- **Live ISO**: Username `alppinos`, Password `alppinos` (auto-login enabled)
- **Installed**: Your user created during installation/OOBE

---

## Installation

### Can I dual boot with Windows?
Yes! The installer supports dual boot. GRUB will detect Windows automatically. Disable Fast Startup and BitLocker in Windows first.

### Does it support Secure Boot?
The ISO includes shim-signed GRUB for Secure Boot support. You may need to enroll the MOK (Machine Owner Key) on first boot. Alternatively, disable Secure Boot in BIOS.

### What filesystems are supported?
- **ext4** (recommended, default)
- **Btrfs** (with snapshots via Snapper)
- **F2FS** (optimized for SSDs)
- **XFS**

LUKS2 encryption is supported for all filesystems.

### Can I install on a USB drive?
Yes, but performance will be limited. Use a USB 3.0+ drive and enable persistence if needed.

### Minimum disk space?
- **Minimal**: 15 GB
- **Standard**: 25 GB
- **Full**: 40 GB
Recommended: 50 GB+ for comfortable use.

---

## Hardware Support

### NVIDIA GPUs
**Yes, supported.** The ISO includes open-source drivers (nouveau). For best performance:
```bash
sudo apt update && sudo apt install nvidia-driver firmware-misc-nonfree
```
Then reboot. Wayland works with NVIDIA 550+ drivers.

### AMD GPUs
**Fully supported** with open-source drivers (amdgpu, RADV). Best out-of-the-box experience.

### Intel GPUs
**Fully supported** with open-source drivers (i915, ANV). Excellent Wayland support.

### Hybrid Graphics (Optimus)
Supported via `optimus-manager` or `nvidia-prime`. Configure in Settings → Power.

### WiFi
Most cards supported via `linux-firmware`. If missing:
```bash
sudo apt update && sudo apt install firmware-linux-nonfree firmware-iwlwifi firmware-realtek
```

### Bluetooth
Supported via BlueZ/blueman. Most adapters work out of the box.

### HiDPI / Fractional Scaling
**Yes!** Configure in Settings → Display. Hyprland supports fractional scaling per monitor.

### Touchscreens
Supported via libinput. Calibrate in Settings → Display.

---

## Desktop Environment

### Why Hyprland?
- Dynamic tiling (dwindle/master layouts)
- Smooth animations
- Excellent Wayland support
- Active development
- Extensible via IPC

### Why AGS instead of Waybar?
AGS (Aylur's GTK Shell) is built on GTK4/libadwaita, offering:
- Native GTK4 widgets (no CSS hacks)
- Better theming integration
- Richer components (dock with magnification, notifications center, OSD, launcher)
- Type-safe configuration (JSONC + SCSS)
- Active development by Aylur

### Can I use Waybar instead?
Yes! Waybar is installed as a fallback. Disable AGS in Settings → AGS and enable Waybar. Your AGS config won't affect Waybar.

### How do I change keybindings?
Settings → Hyprland → Keybindings, or edit `~/.config/hypr/hyprland.conf` directly.

### How do I add/remove dock apps?
Settings → AGS → Dock, or edit `~/.config/ags/config.jsonc`:
```jsonc
"dock": {
    "apps": [
        { "desktop": "org.mozilla.firefox.desktop", "pinned": true }
    ]
}
```

### How do I change the wallpaper?
Settings → Wallpaper, or right-click desktop → "Change Wallpaper".

### How do I take screenshots?
- **Full screen**: `Print` or `SUPER + Print`
- **Region**: `SUPER + Shift + Print` or `SUPER + S`
- **Window**: `SUPER + Ctrl + Print`
Saved to `~/Pictures/Screenshots/`

### How do I lock the screen?
- `SUPER + L`
- `gtklock` command
- Power menu → Lock
- Close laptop lid (configurable)

### How do I access the app launcher?
- `SUPER + Space` (Spotlight-style)
- Click the "grid" icon in the dock
- `SUPER + Shift + Space` for applications category

### How do I open quick settings?
- Click the clock in the top bar
- `SUPER + .` (period)

### How do I open notifications?
- Click the date in the top bar
- `SUPER + ,` (comma)

---

## Configuration

### Where are config files?
| Component | System Default | User Override |
|-----------|----------------|---------------|
| Hyprland | `/usr/share/hyprland/hyprland.conf` | `~/.config/hypr/hyprland.conf` |
| AGS | `/usr/share/alppinos/ags/` | `~/.config/ags/` |
| Kitty | `/etc/kitty/kitty.conf` | `~/.config/kitty/kitty.conf` |
| gtklock | `/usr/share/alppinos/lockscreen/` | `~/.config/gtklock/` |
| GTK | `/etc/gtk-4.0/settings.ini` | `~/.config/gtk-4.0/settings.ini` |
| Qt | `/etc/xdg/qt6ct/qt6ct.conf` | `~/.config/qt6ct/qt6ct.conf` |

### How do I reset to defaults?
```bash
# Hyprland
rm ~/.config/hypr/hyprland.conf

# AGS
rm -rf ~/.config/ags

# gtklock
rm ~/.config/gtklock/gtklock.toml ~/.config/gtklock/gtklock.css

# Then re-login
```

### How do I theme the system?
Settings → Appearance for GTK/Icon/Cursor themes.
For advanced theming, see [THEMING.md](THEMING.md).

### How do I configure multiple monitors?
Settings → Display, or use `wdisplays` (GUI) or `hyprctl monitors` (CLI).

---

## Applications

### How do I install apps?
**Flatpak (recommended):**
```bash
flatpak install flathub org.mozilla.firefox
flatpak install flathub com.visualstudio.code
```

**APT:**
```bash
sudo apt update && sudo apt install package-name
```

**GUI:** Use "Software" app (GNOME Software with Flatpak plugin).

### How do I update?
```bash
# System
sudo apt update && sudo apt full-upgrade

# Flatpak
flatpak update

# Firmware
fwupdmgr refresh && fwupdmgr update
```

Or use Settings → Updates for GUI.

### Can I use Snap/AppImage?
**Snap:** Not included by default. Install `snapd` if needed.
**AppImage:** Works out of the box. Make executable: `chmod +x app.AppImage`

### How do I run Windows apps?
- **Wine/Proton**: `sudo apt install wine protontricks`
- **Bottles** (Flatpak): `flatpak install flathub com.usebottles.bottles`
- **Virtual Machines**: GNOME Boxes, Virt-Manager
- **Distrobox**: `distrobox create -n windows`

### How do I run Android apps?
**Waydroid**: `sudo apt install waydroid` (requires kernel support)

---

## Troubleshooting

### System won't boot / Black screen
1. Try `nomodeset` kernel parameter (edit GRUB, press `e`)
2. For NVIDIA: `nvidia.modeset=0`
3. Check `journalctl -b -1` from live USB

### No WiFi after install
```bash
sudo systemctl restart NetworkManager
sudo rfkill unblock wifi
```

### Audio not working
```bash
wpctl status
# Check default sink/source
wpctl set-default <id>
# Restart PipeWire
systemctl --user restart pipewire wireplumber
```

### Bluetooth not connecting
```bash
bluetoothctl
# power on
# agent on
# default-agent
# scan on
# pair <MAC>
# connect <MAC>
```

### Hyprland crashes / freezes
1. Check logs: `journalctl -u hyprland -f`
2. Try: `hyprctl reload`
3. Disable animations: `decoration { blur { enabled = false } }`
4. Update: `sudo apt update && sudo apt full-upgrade`

### GTK apps look wrong / huge
```bash
# Set GDK scale
export GDK_SCALE=1
export GDK_DPI_SCALE=1
# Or in Settings → Appearance → Scaling
```

### Qt apps don't follow theme
```bash
# Ensure qt6ct is configured
qt6ct
# Or set env vars
export QT_QPA_PLATFORMTHEME=qt6ct
```

### Screen tearing
```bash
# In Hyprland config
general {
    allow_tearing = false
}
# Or for specific monitor
monitor=,preferred,auto,1,vrr,1
```

### Battery draining fast
```bash
# Check power profiles
powerprofilesctl list
powerprofilesctl set balanced
# Or install tlp
sudo apt install tlp && sudo systemctl enable tlp
```

### Kernel parameters not persisting
Edit `/etc/default/grub`:
```bash
GRUB_CMDLINE_LINUX_DEFAULT="quiet splash your_params"
sudo update-grub
```

---

## Development

### How do I build the ISO?
```bash
sudo ./scripts/build-iso.sh --profile standard
```

### How do I build packages?
```bash
sudo ./scripts/build-packages.sh
```

### How do I contribute?
1. Fork the repository
2. Create a feature branch
3. Make changes
4. Test locally
5. Submit PR

See [DEVELOPMENT.md](DEVELOPMENT.md) for details.

### Where do I report bugs?
GitHub Issues: https://github.com/alppinos/AlppinOS/issues

### Where do I request features?
GitHub Discussions: https://github.com/alppinos/AlppinOS/discussions

---

## Community & Support

### Official Links
- **Website**: https://alppinos.org
- **GitHub**: https://github.com/alppinos/AlppinOS
- **Documentation**: https://docs.alppinos.org
- **Discord**: https://discord.gg/alppinos
- **Matrix**: #alppinos:matrix.org

### Getting Help
1. Check this FAQ
2. Search GitHub Issues
3. Ask on Discord/Matrix
4. Open a GitHub Issue (for bugs)

### Donations
AlppinOS is free and open source. If you'd like to support development:
- GitHub Sponsors
- OpenCollective
- Cryptocurrency (addresses on website)

---

## License

AlppinOS components have various licenses:
- **Configurations/Scripts**: MIT
- **Custom Applications**: GPL-3.0
- **Branding/Assets**: CC-BY-SA-4.0
- **Debian Packages**: Respect upstream licenses

See individual files for specific licenses.