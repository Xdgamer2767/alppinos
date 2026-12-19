# AlppinOS

<div align="center">
  <img src="branding/logos/alppinos-logo.png" alt="AlppinOS Logo" width="200"/>
  <br/>
  <strong>A minimal, customizable Linux distribution with macOS-inspired aesthetics</strong>
  <br/>
  <br/>
  <a href="https://github.com/alberpineda/AlppinOS/releases"><img src="https://img.shields.io/github/v/release/alberpineda/AlppinOS?style=flat-square" alt="Latest Release"/></a>
  <a href="https://github.com/alberpineda/AlppinOS/actions"><img src="https://img.shields.io/github/actions/workflow/status/alberpineda/AlppinOS/build-iso.yml?style=flat-square" alt="Build Status"/></a>
  <a href="https://github.com/alberpineda/AlppinOS/blob/main/LICENSE"><img src="https://img.shields.io/github/license/alberpineda/AlppinOS?style=flat-square" alt="License"/></a>
  <a href="https://discord.gg/X8v5rY4v"><img src="https://img.shields.io/discord/X8v5rY4v?style=flat-square&logo=discord&label=Discord" alt="Discord"/></a>
</div>

---

## Features

- **Base**: Debian Testing (Trixie) - modern packages, stable foundation
- **Compositor**: Hyprland - dynamic tiling, smooth animations, Wayland native
- **Shell**: AGS (Aylur's GTK Shell) - GTK4-based dock, bar, notifications, widgets
- **Lock Screen**: gtklock - macOS-style with blur, large clock, media controls
- **Login Screen**: SDDM with custom macOS-inspired theme
- **Settings**: Custom GTK4/libadwaita application for full system configuration
- **First Boot**: OOBE wizard for guided initial setup
- **Installer**: Custom graphical installer (Rust + GTK4)
- **Apps**: Flatpak (Flathub) primary, APT for system packages
- **Theming**: Cohesive macOS-inspired design system across all components

---

## Screenshots

> *Screenshots will be added after first ISO build*

---

## Quick Start

### Download
Get the latest ISO from [GitHub Releases](https://github.com/alppinos/AlppinOS/releases) or [alppinos.org](https://alppinos.org/download).

### Create Bootable USB
```bash
# Linux/macOS
sudo dd if=alppinos-standard-*.iso of=/dev/sdX bs=4M status=progress conv=fsync

# Windows: Use Rufus (https://rufus.ie/) or BalenaEtcher
```

### Boot & Install
1. Boot from USB (UEFI recommended)
2. Select "AlppinOS Live" from GRUB menu
3. On desktop, run **Install AlppinOS** or `alppin-installer`
4. Follow the wizard (language, disk, user, bootloader)
5. Reboot and complete OOBE on first boot

---

## Profiles

| Profile | Size | Includes |
|---------|------|----------|
| `minimal` | ~1.2 GB | Base system only |
| `standard` | ~2.5 GB | Full desktop (Hyprland, AGS, apps) |
| `full` | ~4 GB | Standard + development tools |

---

## Building from Source

### Prerequisites (Debian/Ubuntu)
```bash
sudo apt update && sudo apt install -y \
    live-build debootstrap squashfs-tools xorriso \
    grub-pc-bin grub-efi-amd64-bin \
    rustc cargo \
    meson ninja-build pkg-config gettext \
    libgtk-4-dev libadwaita-1-dev libsass-dev \
    libpulse-dev libnm-dev libbluetooth-dev \
    libupower-glib-dev libsoup-3.0-dev libjson-glib-dev \
    libgirepository-1.0-dev gir1.2-gtk-4.0 gir1.2-adw-1
```

### Build ISO Locally (Recommended)

The ISO build requires significant resources and should be done locally:

```bash
# Clone repository
git clone https://github.com/alppinos/AlppinOS.git
cd AlppinOS

# Build ISO (requires root)
sudo ./scripts/build-iso.sh --profile standard
```

### Build Profiles
- `minimal` - Base system only (~1.2 GB)
- `standard` - Base + Hyprland + AGS + essential apps (default, ~2.5 GB)
- `full` - Standard + development tools (~4 GB)

### Build Output
The ISO will be created in `out/` directory with:
- `alppinos-{profile}-{timestamp}.iso` - The ISO image
- `SHA256SUMS` - SHA256 checksums
- `MD5SUMS` - MD5 checksums

### CI Builds

GitHub Actions CI builds are currently unreliable due to Docker container resource constraints.
For production ISO builds, use the local build method above.

### Build Packages
```bash
sudo ./scripts/build-packages.sh --distribution trixie --arch amd64
```

### Test in QEMU
```bash
# Quick boot test
qemu-system-x86_64 -enable-kvm -cpu host -m 4G -smp 2 \
    -cdrom out/alppinos-standard-*.iso -boot d -display gtk

# Full install test
qemu-img create -f qcow2 test-disk.qcow2 30G
qemu-system-x86_64 -enable-kvm -cpu host -m 4G -smp 2 \
    -drive file=test-disk.qcow2,format=qcow2,if=virtio \
    -cdrom out/alppinos-standard-*.iso -boot d -display gtk
```

---

## Configuration

### Key Config Files
| Component | System Default | User Override |
|-----------|----------------|---------------|
| Hyprland | `/usr/share/hyprland/hyprland.conf` | `~/.config/hypr/hyprland.conf` |
| AGS | `/usr/share/alppinos/ags/` | `~/.config/ags/` |
| gtklock | `/usr/share/alppinos/lockscreen/` | `~/.config/gtklock/` |
| GTK4 | `/etc/gtk-4.0/settings.ini` | `~/.config/gtk-4.0/settings.ini` |
| Qt6 | `/etc/xdg/qt6ct/qt6ct.conf` | `~/.config/qt6ct/qt6ct.conf` |

See [CONFIGURATION.md](docs/CONFIGURATION.md) for full reference.

---

## Theming

AlppinOS uses a cohesive design system with:
- **Colors**: macOS-inspired dark palette
- **Typography**: Inter / JetBrains Mono
- **Spacing**: 4px base unit
- **Blur**: Glassmorphism effects
- **Animations**: Spring physics

See [THEMING.md](docs/THEMING.md) for creating custom themes.

---

## Documentation

- [Installation Guide](docs/INSTALL.md)
- [Configuration Reference](docs/CONFIGURATION.md)
- [Development Guide](docs/DEVELOPMENT.md)
- [Theming Guide](docs/THEMING.md)
- [Build Local Guide](docs/BUILD_LOCAL.md)
- [FAQ](docs/FAQ.md)
- [Changelog](docs/CHANGELOG.md)

---

## Contributing

We welcome contributions! Please see [DEVELOPMENT.md](docs/DEVELOPMENT.md) for:
- Setting up the development environment
- Building and testing
- Code style guidelines
- Pull request process

### Ways to Contribute
- 🐛 Report bugs on [GitHub Issues](https://github.com/alppinos/AlppinOS/issues)
- 💡 Request features on [GitHub Discussions](https://github.com/alppinos/AlppinOS/discussions)
- 📝 Improve documentation
- 🎨 Create themes
- 🔧 Submit PRs for fixes/features

---

## Community

- **Discord**: https://discord.gg/alppinos
- **Matrix**: #alppinos:matrix.org
- **GitHub Discussions**: https://github.com/alppinos/AlppinOS/discussions
- **Website**: https://alppinos.org

---

## License

AlppinOS components have various licenses:
- **Configurations/Scripts**: MIT
- **Custom Applications**: GPL-3.0
- **Branding/Assets**: CC-BY-SA-4.0
- **Debian Packages**: Respect upstream licenses

See individual files for specific licenses.

---

## Acknowledgments

- [Debian](https://debian.org/) - The universal operating system
- [Hyprland](https://hyprland.org/) - Dynamic tiling Wayland compositor
- [AGS](https://github.com/Aylur/ags) - Aylur's GTK Shell
- [gtklock](https://github.com/johanmalm/gtklock) - GTK4 lock screen
- [SDDM](https://github.com/sddm/sddm) - Simple Desktop Display Manager
- [Flatpak](https://flatpak.org/) - Universal application packages
- [PipeWire](https://pipewire.org/) - Multimedia framework
- All open-source projects that make this possible

---

<div align="center">
  <sub>Built with ❤️ by the AlppinOS Team</sub>
  <br/>
  <sub>https://alppinos.org</sub>
</div>