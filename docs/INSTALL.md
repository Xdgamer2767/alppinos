# AlppinOS Installation Guide

## System Requirements

### Minimum
- **CPU**: x86_64 (64-bit) processor
- **RAM**: 2 GB (4 GB recommended)
- **Storage**: 20 GB free space (40 GB recommended)
- **Graphics**: GPU with Vulkan/OpenGL 3.3+ support
- **Firmware**: UEFI or BIOS (UEFI recommended)

### Recommended
- **CPU**: Modern multi-core processor (Intel 8th gen / AMD Ryzen 2000+)
- **RAM**: 8 GB or more
- **Storage**: 50 GB+ SSD (NVMe preferred)
- **Graphics**: Dedicated GPU (NVIDIA, AMD, Intel Arc) with up-to-date drivers

---

## Download

### Official ISOs
Download the latest ISO from:
- **GitHub Releases**: https://github.com/alppinos/AlppinOS/releases
- **Website**: https://alppinos.org/download

### Profiles Available
| Profile | Size | Description |
|---------|------|-------------|
| `minimal` | ~1.2 GB | Base system only, no desktop |
| `standard` | ~2.5 GB | Full desktop with Hyprland, AGS, essential apps |
| `full` | ~4 GB | Standard + development tools |

---

## Creating Bootable Media

### Linux/macOS
```bash
# Identify USB device (e.g., /dev/sdX)
lsblk

# Write ISO (replace sdX with your device)
sudo dd if=alppinos-standard-20240115.iso of=/dev/sdX bs=4M status=progress conv=fsync
sync
```

### Windows
- **Rufus** (recommended): https://rufus.ie/
- **BalenaEtcher**: https://www.balena.io/etcher/
- **Ventoy** (multi-boot): https://www.ventoy.net/

**Rufus settings**:
- Partition scheme: GPT (UEFI) or MBR (BIOS)
- Target system: UEFI (non-CSM) or BIOS/UEFI
- File system: FAT32

---

## Booting

1. Insert USB and restart computer
2. Enter boot menu (typically F12, F2, F8, F10, or Del)
3. Select USB device
4. **UEFI mode**: Select "AlppinOS Live" from GRUB
5. **BIOS mode**: Select "AlppinOS Live" from syslinux menu

### Boot Parameters
Edit GRUB entry (press `e`) to add kernel parameters:
- `nomodeset` - Disable kernel mode setting (for graphics issues)
- `nvidia.modeset=0` - Disable NVIDIA KMS
- `systemd.log_level=debug` - Verbose boot logging

---

## Installation

### Graphical Installer (Recommended)
1. Boot into live environment
2. On desktop, double-click **"Install AlppinOS"** or run:
   ```bash
   alppin-installer
   ```
3. Follow the wizard:
   - **Language**: Select your language
   - **Keyboard**: Choose layout and test
   - **Disk**: Select target disk and partitioning scheme
   - **User**: Create your user account
   - **Bootloader**: Configure GRUB (EFI/BIOS)
   - **Summary**: Review and confirm
   - **Install**: Wait for completion

### Partitioning Options

#### Automatic (Recommended)
- **Erase disk**: Uses entire disk, creates EFI + root + swap
- **Encrypt**: LUKS2 encryption with password

#### Manual
- **EFI System Partition**: 512 MB, FAT32, flags: `boot, esp`
- **Root Partition**: Remaining space, ext4 or Btrfs, mount: `/`
- **Swap Partition** (optional): 2-4 GB, linux-swap

#### Dual Boot
1. Resize existing partition in live environment using GParted
2. Create new partitions in freed space
3. Install AlppinOS to new partitions
4. GRUB will detect other OSes automatically

### Filesystem Choices
| FS | Pros | Cons |
|----|------|------|
| **ext4** | Stable, universal, fast | No snapshots |
| **Btrfs** | Snapshots, compression, RAID | Slightly complex |
| **F2FS** | Optimized for flash/SSD | Limited repair tools |

---

## Post-Installation

### First Boot (OOBE)
On first boot after installation, the **AlppinOS Setup** wizard runs:
1. **Language & Region**
2. **Keyboard Layout** (with interactive test)
3. **Network** (Wi-Fi/Ethernet)
4. **Online Accounts** (optional: Google, Microsoft, Nextcloud)
5. **User Account** (name, password, avatar, auto-login)
6. **Privacy** (telemetry, location, crash reports)
7. **Updates** (auto-update preferences)
8. **Complete** - System reboots to login

### Essential Commands
```bash
# Update system
sudo apt update && sudo apt full-upgrade

# Install Flatpak apps
flatpak install flathub org.mozilla.firefox

# Enable additional services
sudo systemctl enable --now docker
sudo systemctl enable --now libvirtd

# Configure NVIDIA (if applicable)
sudo apt install nvidia-driver firmware-misc-nonfree
```

### Hyprland Configuration
User config: `~/.config/hypr/hyprland.conf`
System default: `/usr/share/hyprland/hyprland.conf`

### AGS Configuration
User config: `~/.config/ags/`
System default: `/usr/share/alppinos/ags/`

### Screen Lock (gtklock)
```bash
# Manual lock
gtklock

# Configure
cp /usr/share/alppinos/lockscreen/gtklock.* ~/.config/gtklock/
```

---

## Troubleshooting

### Boot Issues
| Problem | Solution |
|---------|----------|
| Black screen after GRUB | Add `nomodeset` to kernel params |
| UEFI not detected | Disable Secure Boot in BIOS |
| Keyboard not working | Try `i8042.nopnp` kernel param |

### Graphics Issues
| Problem | Solution |
|---------|----------|
| NVIDIA no Wayland | Install `nvidia-driver`, reboot |
| Flickering/tearing | Set `allow_tearing = false` in Hyprland |
| Wrong resolution | Configure monitors in Settings → Display |

### Network Issues
| Problem | Solution |
|---------|----------|
| WiFi not showing | `sudo rfkill unblock wifi` |
| No internet after install | `sudo systemctl restart NetworkManager` |
| DNS not resolving | `sudo systemctl restart systemd-resolved` |

### Audio Issues
| Problem | Solution |
|---------|----------|
| No sound | `wpctl status` check default sink |
| Bluetooth audio | Pair in Settings → Bluetooth, select A2DP |
| Microphone | Check `wpctl status` input devices |

---

## Dual Boot with Windows

1. **Disable Fast Startup** in Windows (Control Panel → Power Options)
2. **Disable BitLocker** on target partition
3. **Resize partition** from Windows (Disk Management) or live USB
4. **Install AlppinOS** to free space
5. **GRUB** will add Windows entry automatically

### Fix Windows Boot
If Windows doesn't appear in GRUB:
```bash
sudo update-grub
sudo grub-install --target=x86_64-efi --efi-directory=/boot/efi
```

---

## Support

- **Documentation**: https://docs.alppinos.org
- **GitHub Issues**: https://github.com/alppinos/AlppinOS/issues
- **Discord**: https://discord.gg/alppinos
- **Matrix**: #alppinos:matrix.org
- **Email**: support@alppinos.org

---

## License

AlppinOS is free software distributed under various licenses:
- Configuration files: MIT
- Custom applications: GPL-3.0
- Branding assets: CC-BY-SA-4.0
- Debian packages: Respect upstream licenses

See individual files for specific licenses.