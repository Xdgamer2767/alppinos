#!/bin/bash
# AlppinOS Build Verification Script
# Verifies the project structure and key files before building

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/.."
ERRORS=0
WARNINGS=0

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log_info() { echo -e "${BLUE}[INFO]${NC} $*"; }
log_success() { echo -e "${GREEN}[OK]${NC} $*"; }
log_warning() { echo -e "${YELLOW}[WARN]${NC} $*"; ((WARNINGS++)); }
log_error() { echo -e "${RED}[ERROR]${NC} $*"; ((ERRORS++)); }

check_file() {
    local file="$1"
    local desc="$2"
    if [[ -f "$PROJECT_ROOT/$file" ]]; then
        log_success "$desc: $file"
        return 0
    else
        log_error "$desc: $file (MISSING)"
        return 1
    fi
}

check_dir() {
    local dir="$1"
    local desc="$2"
    if [[ -d "$PROJECT_ROOT/$dir" ]]; then
        log_success "$desc: $dir"
        return 0
    else
        log_error "$desc: $dir (MISSING)"
        return 1
    fi
}

check_executable() {
    local file="$1"
    local desc="$2"
    if [[ -f "$PROJECT_ROOT/$file" && -x "$PROJECT_ROOT/$file" ]]; then
        log_success "$desc: $file (executable)"
        return 0
    elif [[ -f "$PROJECT_ROOT/$file" ]]; then
        log_warning "$desc: $file (not executable)"
        return 1
    else
        log_error "$desc: $file (MISSING)"
        return 1
    fi
}

echo "========================================="
echo "AlppinOS Build Verification"
echo "========================================="
echo ""

# Check directory structure
log_info "Checking directory structure..."
check_dir "iso-build/live-build" "Live build directory"
check_dir "iso-build/live-build/auto" "Auto config directory"
check_dir "iso-build/live-build/config/package-lists" "Package lists directory"
check_dir "iso-build/live-build/config/hooks/normal" "Hooks directory"
check_dir "installer" "Installer directory"
check_dir "installer/src" "Installer source"
check_dir "packages" "Packages directory"
check_dir "config/hyprland" "Hyprland config"
check_dir "config/ags" "AGS config"
check_dir "config/lock-screen" "Lock screen config"
check_dir "config/sddm-theme/alppinos" "SDDM theme"
check_dir "branding/logos" "Logos"
check_dir "branding/wallpapers" "Wallpapers"
check_dir "oobe" "OOBE directory"
check_dir "settings-app" "Settings app directory"
check_dir "scripts" "Scripts directory"
check_dir ".github/workflows" "GitHub workflows"
check_dir "docs" "Documentation"

echo ""

# Check live-build files
log_info "Checking live-build configuration..."
check_file "iso-build/live-build/auto/config" "Auto config script"
check_file "iso-build/live-build/config/package-lists/alppinos-base.list.chroot" "Base package list"
check_file "iso-build/live-build/config/package-lists/alppinos-desktop.list.chroot" "Desktop package list"
check_file "iso-build/live-build/config/package-lists/alppinos-ags.list.chroot" "AGS package list"
check_file "iso-build/live-build/config/package-lists/alppinos-apps.list.chroot" "Apps package list"
check_file "iso-build/live-build/config/hooks/normal/9998-ags-config.chroot" "AGS build hook"
check_file "iso-build/live-build/config/hooks/normal/9999-custom-config.chroot" "Custom config hook"

echo ""

# Check package metadata
log_info "Checking package metadata..."
for pkg in alppinos-base alppinos-desktop alppinos-ags alppinos-config alppinos-branding alppinos-sddm-theme alppinos-lockscreen alppinos-settings alppinos-oobe alppinos-installer; do
    check_file "packages/$pkg/debian/control" "$pkg control file"
done

echo ""

# Check core configurations
log_info "Checking core configurations..."
check_file "config/hyprland/hyprland.conf" "Hyprland config"
check_file "config/ags/config.jsonc" "AGS config"
check_file "config/ags/style.scss" "AGS styles"
check_file "config/lock-screen/gtklock.toml" "gtklock config"
check_file "config/lock-screen/gtklock.css" "gtklock styles"
check_file "config/sddm-theme/alppinos/theme.conf" "SDDM theme config"
check_file "config/sddm-theme/alppinos/Main.qml" "SDDM main QML"
check_file "config/sddm-theme/alppinos/Components/PasswordField.qml" "SDDM password field"
check_file "config/sddm-theme/alppinos/Components/UserItem.qml" "SDDM user item"
check_file "config/sddm-theme/alppinos/Components/SessionButton.qml" "SDDM session button"
check_file "config/sddm-theme/alppinos/Components/PowerButton.qml" "SDDM power button"

echo ""

# Check branding
log_info "Checking branding assets..."
check_file "branding/logos/alppinos-logo.svg" "Main logo"
check_file "branding/logos/alppinos-logo-small.svg" "Small logo"
check_file "branding/wallpapers/default.svg" "Default wallpaper"

echo ""

# Check scripts
log_info "Checking build scripts..."
check_executable "scripts/build-iso.sh" "ISO build script"
check_executable "scripts/build-packages.sh" "Package build script"
check_executable "scripts/verify-build.sh" "Verification script"

echo ""

# Check installer
log_info "Checking installer..."
check_file "installer/Cargo.toml" "Installer Cargo.toml"
check_file "installer/src/main.rs" "Installer main.rs"

echo ""

# Check settings app
log_info "Checking settings app..."
check_file "settings-app/Cargo.toml" "Settings app Cargo.toml"
check_file "settings-app/src/windows/main_window.rs" "Settings main window"
check_file "settings-app/src/pages.rs" "Settings pages"

echo ""

# Check OOBE
log_info "Checking OOBE..."
check_file "oobe/Cargo.toml" "OOBE Cargo.toml"

echo ""

# Check CI/CD
log_info "Checking CI/CD workflows..."
check_file ".github/workflows/build-packages.yml" "Package build workflow"
check_file ".github/workflows/build-iso.yml" "ISO build workflow"
check_file ".github/workflows/test-install.yml" "Install test workflow"

echo ""

# Check documentation
log_info "Checking documentation..."
for doc in INSTALL.md CONFIGURATION.md DEVELOPMENT.md THEMING.md FAQ.md CHANGELOG.md; do
    check_file "docs/$doc" "$doc"
done

echo ""
echo "========================================="
echo "Verification Summary"
echo "========================================="
echo -e "Errors: ${RED}$ERRORS${NC}"
echo -e "Warnings: ${YELLOW}$WARNINGS${NC}"

if [[ $ERRORS -eq 0 ]]; then
    echo -e "${GREEN}All checks passed!${NC}"
    exit 0
else
    echo -e "${RED}Some checks failed. Please fix the errors above.${NC}"
    exit 1
fi