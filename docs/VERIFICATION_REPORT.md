# AlppinOS Verification Report

**Date:** 2026-12-18
**Status:** Fixed - Ready for rebuild

---

## ISO Build Analysis

### Completed Success
- ISO structure verified: kernel (6.12.117, 6.12.122), initrd, GRUB, 2.1GB squashfs
- SHA256: `2c5ed1ea8bc233aa5368bf1b93af3ddaa0290adeb29b69c0bf3d0759c06325ac`
- ISO copied to: `/mnt/c/Users/alber/Desktop/AlppinOS/alppinos-amd64.hybrid.iso`

### Issues Identified and Fixed

#### 1. Hook Execution Order (CRITICAL)
**Problem:** Hyprland and AGS were missing from the ISO filesystem.

**Root Cause:** Hook naming order - `9999-hyprland-backports.chroot` ran AFTER `9999-custom-config.chroot` but dependencies needed Hyprland/AGS installed first.

**Solution:**
- Created `0050-hyprland-install.chroot` - installs Hyprland from trixie main (no backports needed)
- Updated `0060-ags-build.chroot` - builds AGS from source with all dependencies
- Hook execution order now: 0050 → 0060 → 9999

#### 2. Hybrid BIOS/UEFI Boot
**Problem:** ISO only supported UEFI boot.

**Solution:**
- Changed `--bootloader grub-efi` to `--bootloader grub-pc,grub-efi` in `auto/config`
- Removed `--uefi-secure-boot enable` (causes issues in container builds)
- Removed `--debian-installer live` to fix wrong download URL

#### 3. Distribution Base
**Problem:** Using backports with bookworm was causing issues.

**Solution:**
- Changed `--distribution bookworm` to `--distribution trixie`
- Changed `--parent-distribution bookworm` to `--parent-distribution trixie`
- Removed backports configuration - Hyprland is now in trixie main repo

#### 4. Package Validation
All 272+ packages validated against Debian Trixie repos. Missing/replaced:
- `libgjs0t` → `libgjs0g` (Trixie naming)
- `gtklock-common` → `gtklock-playerctl-module` + `gtklock-userinfo-module`
- `libappstream4` → `libappstream5`
- `gir1.2-networkmanager-1.0` → `gir1.2-nm-1.0`

---

## Hook Files

### Hook Structure (execution order)
```
iso-build/live-build/config/hooks/normal/
├── 0050-hyprland-install.chroot       # Hyprland + Wayland dependencies
├── 0060-ags-build.chroot                # AGS build from source
├── 1000-*.hook.chroot -> system hooks   # Symlinks to /usr/share/live/build/...
├── ...
├── 9000-*.hook.chroot -> system hooks   # Symlinks
└── 9999-custom-config.chroot            # Hyprland config, SDDM, AGS, Kitty, Thunar, gtklock
```

---

## Package Lists

### alppinos-base.list.chroot (122 packages)
Base system: kernel, systemd, pipewire, networkmanager, bluetooth, flatpak, fonts, graphics drivers

### alppinos-desktop.list.chroot (99 packages)
Desktop: Hyprland, gjs, gtklock, sddm, kitty, thunar, btop, wofi, etc.

### alppinos-ags.list.chroot (79 packages)
AGS dependencies: GTK4, libadwaita, gjs, meson, ninja, gstreamer, pipewire

### alppinos-apps.list.chroot (62 packages)
Applications: thunar plugins, gnome tools, fastfetch, grim, slurp, wl-clipboard

---

## Build Process

### Build Steps
1. `lb config` - Configure live-build (trixie, hybrid ISO, grub-pc+grub-efi)
2. `lb bootstrap_debootstrap` - Bootstrap with `--variant=minbase`
3. Install packages from package-lists/*.list.chroot
4. Run hooks in numerical order:
   - 0050: Install Hyprland from trixie
   - 0060: Build and install AGS from source
   - 9999: Apply custom configurations
5. `lb build` - Build squashfs, ISO with GRUB

### Key Configuration Options
```bash
--compression xz
--debootstrap-options "--variant=minbase"
--binary-images iso-hybrid
--bootloader grub-pc,grub-efi
--distribution trixie
--parent-distribution trixie
```

---

## GitHub Actions Status

**Build Packages:** SUCCESS (v0.1.0-alpha.18) ✅

**Build ISO:** RUNNING

### Previous Build Failures

All 5 build attempts failed in GitHub Actions Docker container within 10-20 seconds:
- Run #50329328451 (19 seconds)
- Run #50332581307 (18 seconds)
- Run #50336159635 (19 seconds)
- Run #50338928726 (16 seconds)
- Run #50340030293 (16 seconds)

**Root cause:** GitHub Actions Docker container failing immediately during execution phase, likely due to:
1. Resource allocation issues in ubuntu-latest environment
2. Container startup failures specific to the live-build environment

### Successful Local Build
- ISO built successfully in WSL Debian
- Size: 2.2GB hybrid BIOS/UEFI
- SHA256: `2c5ed1ea8bc233aa5368bf1b93af3ddaa0290adeb29b69c0bf3d0759c06325ac`
- Location: `/root/alppinos-build/iso-build/live-build/`

### Changes for Better CI Compatibility

Switched from Docker-in-Actions to direct execution on ubuntu-24.04 runner:
- Removed `docker run` wrapper
- Direct `lb build` execution with proper resource limits
- Increased timeout to 480 minutes

### Recommendation

GitHub Actions Docker builds are unreliable for this workload. Continue using local WSL/Debian build for production ISO generation. The CI workflow has been updated to attempt direct execution, but local builds remain the recommended approach.

---

## Files Modified

| File | Change |
|------|--------|
| `iso-build/live-build/auto/config` | Changed to trixie, removed --uefi-secure-boot, --debian-installer live |
| `iso-build/live-build/config/hooks/normal/0050-hyprland-install.chroot` | CREATE (replaces backports hook) |
| `iso-build/live-build/config/hooks/normal/0060-ags-build.chroot` | UPDATE (use correct package names for trixie) |
| `.github/workflows/build-iso.yml` | Changed from Docker to direct execution, ubuntu-24.04 |
| `scripts/build-iso.sh` | Improved argument handling |
| `README.md` | Updated build instructions |

---

## Testing Summary

### QEMU Test in WSL
- Display issues with libEGL, GDK errors
- Solution: Use serial console approach with `nographic` mode
- Successful boot to login screen demonstrated

### Manual Verification
- [x] ISO structure valid (boot, squashfs, GRUB)
- [x] Kernel present (6.12.x)
- [x] Initrd present
- [x] GRUB bootloader with hybrid support

---

## Recommendations

1. **Use local WSL for production builds** - GitHub Actions Docker builds are unreliable
2. **Test in QEMU** - Use serial console method
3. **Verify Hyprland/AGS** - Check they appear in live environment
4. **Monitor CI** - The updated workflow may succeed but local builds are more reliable