# AlppinOS Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased] - Development

### Added
- Initial project structure and architecture
- Debian-based live-build configuration (Trixie/Testing)
- Meta-packages: alppinos-base, alppinos-desktop, alppinos-ags, alppinos-apps, alppinos-config, alppinos-branding, alppinos-sddm-theme, alppinos-lockscreen, alppinos-settings, alppinos-oobe, alppinos-installer
- Hyprland configuration with macOS-inspired keybindings, animations, and window rules
- AGS (Aylur's GTK Shell) configuration with:
  - Top bar (workspaces, window title, clock, system tray, audio, network, bluetooth, battery, power)
  - Bottom dock with magnification (macOS-style)
  - Notification center (right sidebar)
  - On-screen display (volume, brightness, media)
  - Quick settings panel
  - Spotlight-style app launcher
  - Widgets (weather, calendar, system monitor, clipboard)
  - Power menu
- gtklock configuration (macOS-style lock screen):
  - Large centered clock (Inter Light, 96px)
  - Date, user avatar, username
  - Password entry with animated dots
  - Battery indicator
  - Media controls
  - Blur background
- SDDM theme (macOS-style login screen):
  - Centered user avatar and name
  - Password field with show/hide toggle
  - Session, language, accessibility buttons
  - Sleep, restart, shutdown buttons
  - Dynamic wallpaper with blur
- Branding assets:
  - AlppinOS logo (SVG, multiple variants)
  - Default wallpaper (minimal alpine gradient)
  - Color palette (macOS-inspired dark theme)
- Build scripts:
  - `build-iso.sh` with minimal/standard/full profiles
  - `build-packages.sh` for .deb package building
- CI/CD workflows:
  - Package building on tags
  - Weekly ISO builds
  - Installation testing in QEMU
- Documentation:
  - INSTALL.md (installation guide)
  - CONFIGURATION.md (configuration reference)
  - DEVELOPMENT.md (development guide)
  - THEMING.md (theming guide)
  - FAQ.md (frequently asked questions)
- Settings application structure (GTK4/libadwaita):
  - Appearance, Wallpaper, Hyprland, AGS, Waybar, Keyboard, Display, Lockscreen
  - Audio, Network, Bluetooth, Power, Users, Apps, Startup, Updates, About
- OOBE (First Boot Wizard) structure
- Custom installer structure (Rust + GTK4)

### Changed
- N/A (initial development)

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

---

## Version History Template

## [X.Y.Z] - YYYY-MM-DD

### Added
- New features

### Changed
- Changes in existing functionality

### Deprecated
- Soon-to-be removed features

### Removed
- Removed features

### Fixed
- Bug fixes

### Security
- Security improvements

---

## Release Types

| Type | Description | Example |
|------|-------------|---------|
| **Major** | Breaking changes, new architecture | 1.0.0 → 2.0.0 |
| **Minor** | New features, backward compatible | 1.0.0 → 1.1.0 |
| **Patch** | Bug fixes, backward compatible | 1.0.0 → 1.0.1 |
| **Pre-release** | Alpha, beta, release candidates | 1.0.0-alpha.1, 1.0.0-beta.2, 1.0.0-rc.1 |

## Release Schedule

- **Stable**: Every 6 months (aligned with Debian Testing freeze)
- **Point releases**: As needed for critical fixes
- **Security updates**: Within 48 hours of Debian security advisories

## Support Policy

| Release | Support Duration |
|---------|------------------|
| Latest stable | 12 months |
| Previous stable | 6 months (security only) |
| Development | Rolling (best effort) |

---

## Contributing to Changelog

When adding entries:
1. Use the appropriate category (Added, Changed, Deprecated, Removed, Fixed, Security)
2. Write in past tense ("Added feature" not "Add feature")
3. Reference issues/PRs where applicable
4. Keep entries concise but descriptive
5. Group related changes under subheadings if needed

Example:
```markdown
### Added
- New AGS widget for system monitoring (#142)
- Support for fractional scaling in Hyprland config (#98)

### Fixed
- gtklock not unlocking on fingerprint readers (#156)
- SDDM theme not loading on HiDPI displays (#89)
```