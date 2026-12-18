# AlppinOS Local Build Guide

## Overview

The ISO build requires significant resources and should be done locally on a Debian/Ubuntu system, preferably Debian Testing (Trixie) or Ubuntu 24.04+.

## Prerequisites

```bash
sudo apt update && sudo apt install -y \
    live-build debootstrap squashfs-tools xorriso \
    grub-pc-bin grub-efi-amd64-bin \
    rustc cargo \
    meson ninja-build pkg-config gettext \
    libgtk-4-dev libadwaita-1-dev libsass1 \
    libpulse-dev libnm-dev libbluetooth-dev \
    libupower-glib-dev libsoup-3.0-dev libjson-glib-dev \
    libgirepository-1.0-dev \
    gir1.2-gtk-4.0 gir1.2-adw-1 \
    ca-certificates gjs git
```

## Build ISO

```bash
# Clone repository
git clone https://github.com/alppinos/AlppinOS.git
cd AlppinOS

# Build ISO (requires root)
sudo ./scripts/build-iso.sh --profile standard
```

## Build Profiles

| Profile | Size | Description |
|---------|------|-------------|
| `minimal` | ~1.2 GB | Base system only |
| `standard` | ~2.5 GB | Full desktop (default) |
| `full` | ~4 GB | Standard + development tools |

## Build Time

- On a modern machine with SSD: 2-4 hours
- On WSL2 Debian: 3-5 hours
- Build output: `out/alppinos-{profile}-{timestamp}.iso`

## Verification

After build completes, verify the ISO:

```bash
# Check ISO exists
ls -la out/*.iso

# Verify checksums
cd out
sha256sum -c SHA256SUMS
md5sum -c MD5SUMS
```

## Test in QEMU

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

## Troubleshooting

### Build fails with "hyprland not found"
Ensure you're on Trixie or compatible Debian release. Hyprland is in trixie main repo.

### AGS build fails
Check network connectivity - the hook clones from GitHub. If behind firewall, ensure HTTPS access to github.com.

### GRUB installation fails
Ensure `grub-pc-bin` and `grub-efi-amd64-bin` are installed. Run as root.

### Low disk space
Build requires ~15GB free for intermediate files. Clean with:
```bash
sudo ./scripts/build-iso.sh --clean --profile standard
```

## Expected Output

```
[INFO] Starting AlppinOS ISO build
[INFO] Profile: standard
[INFO] Output directory: ./out
[INFO] Checking dependencies...
[SUCCESS] All dependencies found
[INFO] Configuring package lists for profile: standard
[INFO] Running lb config...
[INFO] Running lb build...
...
[SUCCESS] ISO build completed in 12345s
[SUCCESS] ISO created: out/alppinos-standard-20261218-XXXXX.iso (2.5GB)
```

## Files Modified for Local Build

- `iso-build/live-build/auto/config` - Uses trixie base
- `scripts/build-iso.sh` - Improved error handling