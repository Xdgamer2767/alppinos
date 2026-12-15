# AlppinOS Development Guide

## Getting Started

### Prerequisites

#### Build Environment (Debian/Ubuntu)
```bash
sudo apt update && sudo apt install -y \
    live-build debootstrap squashfs-tools xorriso \
    grub-pc-bin grub-efi-amd64-bin \
    pbuilder debootstrap debhelper devscripts lintian \
    gnupg curl git \
    docker.io docker-compose \
    rustc cargo \
    nodejs npm \
    meson ninja-build pkg-config gettext \
    libgtk-4-dev libadwaita-1-dev libsass-dev \
    libpulse-dev libnm-dev libbluetooth-dev \
    libupower-glib-dev libsoup-3.0-dev libjson-glib-dev \
    libgirepository-1.0-dev gir1.2-gtk-4.0 gir1.2-adw-1
```

#### Enable Docker without sudo
```bash
sudo usermod -aG docker $USER
newgrp docker
```

---

## Project Structure

```
AlppinOS/
├── iso-build/              # live-build configuration
│   └── live-build/
│       ├── auto/config     # live-build auto config
│       ├── config/
│       │   ├── package-lists/  # Package lists per profile
│       │   ├── hooks/          # Chroot hooks
│       │   └── includes.chroot/ # Files to include in ISO
│       └── build/           # Build output (generated)
├── installer/              # Custom installer (Rust + GTK4)
│   ├── src/
│   │   ├── main.rs
│   │   ├── wizard/          # Wizard pages
│   │   └── backend/         # Installation logic
│   └── Cargo.toml
├── packages/               # Custom .deb packages
│   ├── alppinos-base/
│   ├── alppinos-ags/
│   ├── alppinos-desktop/
│   ├── alppinos-config/
│   ├── alppinos-branding/
│   ├── alppinos-sddm-theme/
│   ├── alppinos-lockscreen/
│   ├── alppinos-settings/
│   ├── alppinos-oobe/
│   └── alppinos-installer/
├── config/                 # System-wide configurations
│   ├── hyprland/
│   ├── ags/
│   ├── lock-screen/
│   └── sddm-theme/
├── branding/               # Visual assets
│   ├── logos/
│   ├── wallpapers/
│   ├── grub-theme/
│   ├── gtk-theme/
│   ├── icon-theme/
│   └── cursors/
├── oobe/                   # First boot wizard
├── settings-app/           # Settings application
├── scripts/                # Build scripts
├── .github/workflows/      # CI/CD
└── docs/                   # Documentation
```

---

## Building

### Build Packages
```bash
# Build all packages
sudo ./scripts/build-packages.sh --distribution trixie --arch amd64

# Build specific package
cd packages/alppinos-base
debuild -S -sa -uc -us
sudo pbuilder build --distribution trixie --architecture amd64 ../alppinos-base_1.0.0.dsc
```

### Build ISO
```bash
# Standard profile
sudo ./scripts/build-iso.sh --profile standard --output-dir ./out

# Minimal profile
sudo ./scripts/build-iso.sh --profile minimal

# Full profile
sudo ./scripts/build-iso.sh --profile full
```

### Build AGS from Source
```bash
git clone https://github.com/Aylur/ags.git
cd ags
meson setup build --prefix=/usr --buildtype=release
ninja -C build
sudo ninja -C build install
```

### Build Settings App
```bash
cd settings-app
cargo build --release
sudo cargo install --path .
```

### Build Installer
```bash
cd installer
cargo build --release
sudo cp target/release/alppin-installer /usr/local/bin/
```

### Build OOBE
```bash
cd oobe
cargo build --release
sudo cp target/release/alppin-oobe /usr/local/bin/
```

---

## Testing

### Test ISO in QEMU
```bash
# Quick boot test
qemu-system-x86_64 \
    -enable-kvm -cpu host -m 4G -smp 2 \
    -cdrom out/alppinos-standard-20240115.iso \
    -boot d -display gtk

# Full install test
qemu-img create -f qcow2 test-disk.qcow2 30G
qemu-system-x86_64 \
    -enable-kvm -cpu host -m 4G -smp 2 \
    -drive file=test-disk.qcow2,format=qcow2,if=virtio \
    -cdrom out/alppinos-standard-20240115.iso \
    -boot d -display gtk
```

### Test in VirtualBox
1. Create new VM: Linux / Debian (64-bit)
2. RAM: 4 GB+, CPU: 2+
3. Storage: Use ISO as optical drive
4. Enable EFI: System → Enable EFI
5. Graphics: VMSVGA, 3D acceleration

### Test in VMware
Similar to VirtualBox, ensure UEFI firmware is selected.

---

## Development Workflow

### 1. Fork & Clone
```bash
git clone https://github.com/yourusername/AlppinOS.git
cd AlppinOS
```

### 2. Create Feature Branch
```bash
git checkout -b feature/amazing-feature
```

### 3. Make Changes
- Edit configurations in `config/`
- Update package lists in `iso-build/live-build/config/package-lists/`
- Modify branding in `branding/`
- Update scripts in `scripts/`

### 4. Test Locally
```bash
# Build packages
sudo ./scripts/build-packages.sh --clean

# Build ISO
sudo ./scripts/build-iso.sh --profile standard --clean

# Test in VM
./scripts/test-vm.sh out/alppinos-standard-*.iso
```

### 5. Commit & Push
```bash
git add .
git commit -m "feat: add amazing feature"
git push origin feature/amazing-feature
```

### 6. Create Pull Request
- Target: `main` branch
- Include screenshots for UI changes
- Reference related issues

---

## Adding Packages

### New Meta-Package
1. Create directory in `packages/`
2. Add `debian/control` with dependencies
3. Add `debian/install` for file placement (if needed)
4. Add to build order in `scripts/build-packages.sh`
5. Add to ISO package lists

### Example: `alppinos-newapp`
```
packages/alppinos-newapp/
├── debian/
│   ├── control
│   ├── install
│   ├── changelog
│   ├── copyright
│   └── rules
```

### `debian/control` Template
```ini
Source: alppinos-newapp
Section: metapackages
Priority: optional
Maintainer: AlppinOS Team <team@alppinos.org>
Build-Depends: debhelper-compat (= 13)
Standards-Version: 4.6.2

Package: alppinos-newapp
Architecture: all
Depends: ${misc:Depends}, package1, package2, package3
Description: Description of the meta-package
 Long description here.
```

---

## Modifying Configurations

### Hyprland
1. Edit `config/hyprland/hyprland.conf`
2. Test: `hyprctl reload`
3. Rebuild `alppinos-config` package

### AGS
1. Edit `config/ags/config.jsonc` and/or `config/ags/style.scss`
2. Test: `ags -q && ags`
3. Rebuild `alppinos-config` package

### gtklock
1. Edit `config/lock-screen/gtklock.toml` and/or `config/lock-screen/gtklock.css`
2. Test: `gtklock --debug`
3. Rebuild `alppinos-lockscreen` package

### SDDM Theme
1. Edit `config/sddm-theme/alppinos/*.qml`
2. Test: `sddm-greeter --test-mode --theme /path/to/theme`
3. Rebuild `alppinos-sddm-theme` package

---

## Branding Guidelines

### Colors (macOS-inspired)
```scss
// Primary
$blue: #007AFF;
$green: #30D158;
$red: #FF453A;
$orange: #FF9F0A;
$purple: #BF5AF2;
$pink: #FF2D55;
$teal: #5AC8FA;
$yellow: #FFCC00;

// Surfaces
$surface: #1D1D1F;
$surface-elevated: #2C2C2E;
$surface-hover: #38383A;

// Text
$text-primary: #FFFFFF;
$text-secondary: rgba(235, 235, 245, 0.6);
$text-tertiary: rgba(235, 235, 245, 0.3);
```

### Typography
- **UI Font**: Inter (fallback: SF Pro Display, Noto Sans)
- **Mono Font**: JetBrains Mono (fallback: SF Mono)
- **Display**: Inter Light, -4px letter spacing

### Spacing
- Base unit: 4px
- Scale: 4, 8, 12, 16, 24, 32, 48, 64

### Border Radius
- Small: 8px
- Medium: 12px
- Large: 16px
- XL: 20px
- Full: 100px (pill)

### Blur
- Light: 8px
- Medium: 12px
- Heavy: 20px
- Ultra: 40px

---

## CI/CD Pipeline

### GitHub Actions Workflows
| Workflow | Trigger | Purpose |
|----------|---------|---------|
| `build-packages.yml` | Tags, manual | Build .deb packages |
| `build-iso.yml` | Weekly, tags, manual | Build ISO images |
| `test-install.yml` | Manual | Test ISO installation |

### Running Locally
```bash
# Use act to run workflows locally
act -j build-packages
act -j build-iso
```

---

## Releasing

### Versioning
We use **Semantic Versioning** (MAJOR.MINOR.PATCH):
- MAJOR: Breaking changes
- MINOR: New features
- PATCH: Bug fixes

### Release Process
1. Update version in all `Cargo.toml` and `debian/changelog`
2. Create tag: `git tag -a v1.0.0 -m "Release v1.0.0"`
3. Push tag: `git push origin v1.0.0`
4. GitHub Actions builds packages and ISO
5. Create GitHub Release with artifacts
6. Update website/downloads

### Changelog Format
```markdown
## [1.0.0] - 2024-01-15
### Added
- Initial release
- Hyprland + AGS desktop
- Custom installer
- macOS-inspired theming

### Changed
- Updated to Debian Trixie base

### Fixed
- NVIDIA Wayland support
```

---

## Debugging

### Live Build Logs
```bash
# Build with verbose output
lb build --verbose 2>&1 | tee build.log

# Check chroot
sudo chroot iso-build/live-build/chroot
```

### Package Build Logs
```bash
# pbuilder logs
cat /var/cache/pbuilder/build/*.log

# debuild output
debuild -S -sa -uc -us 2>&1 | tee build.log
```

### ISO Debug
```bash
# Mount ISO
sudo mount -o loop,ro out/alppinos-*.iso /mnt
ls -la /mnt

# Check squashfs
unsquashfs -l iso-build/live-build/binary/live/filesystem.squashfs
```

### Runtime Debug
```bash
# Hyprland logs
journalctl -u hyprland -f

# AGS logs
ags -d

# SDDM logs
journalctl -u sddm -f

# NetworkManager logs
journalctl -u NetworkManager -f
```

---

## Contributing

### Code Style
- **Rust**: `cargo fmt`, `cargo clippy`
- **Shell**: `shellcheck`
- **JSON/TOML**: Prettier
- **SCSS**: Stylelint

### Commit Messages
```
feat: add new feature
fix: bug fix
docs: documentation changes
style: formatting changes
refactor: code restructuring
test: adding tests
chore: maintenance tasks
```

### Pull Request Checklist
- [ ] Tests pass
- [ ] Documentation updated
- [ ] No breaking changes (or documented)
- [ ] Screenshots for UI changes
- [ ] Changelog entry added

---

## Resources

### Upstream Documentation
- **Debian Live Build**: https://live-team.pages.debian.net/live-manual/
- **Hyprland Wiki**: https://wiki.hyprland.org/
- **AGS Docs**: https://aylur.github.io/ags/
- **GTK4 Docs**: https://docs.gtk.org/gtk4/
- **libadwaita Docs**: https://gnome.pages.gitlab.gnome.org/libadwaita/
- **SDDM Theming**: https://github.com/sddm/sddm/wiki/Theming

### Community
- **Discord**: https://discord.gg/alppinos
- **Matrix**: #alppinos:matrix.org
- **GitHub Discussions**: https://github.com/alppinos/AlppinOS/discussions