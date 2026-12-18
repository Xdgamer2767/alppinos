#!/bin/bash
# AlppinOS ISO Build Script
# Usage: ./build-iso.sh [--profile minimal|standard|full] [--output-dir DIR] [--clean]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ISO_BUILD_DIR="$PROJECT_ROOT/iso-build/live-build"
OUTPUT_DIR="${OUTPUT_DIR:-$PROJECT_ROOT/out}"
PROFILE="${PROFILE:-standard}"
CLEAN="${CLEAN:-false}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${BLUE}[INFO]${NC} $*"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $*"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $*"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $*"
}

show_help() {
    cat <<EOF
AlppinOS ISO Build Script

Usage: $0 [OPTIONS]

Options:
    --profile PROFILE     Build profile: minimal, standard, full (default: standard)
    --output-dir DIR      Output directory for ISO (default: ./out)
    --clean               Clean build directory before building
    --help                Show this help message

Profiles:
    minimal  - Base system only (no desktop, no AGS)
    standard - Base + Hyprland + AGS + essential apps
    full     - Standard + additional apps + development tools

Examples:
    $0 --profile standard
    $0 --profile full --output-dir /mnt/builds
    $0 --clean --profile standard
EOF
}

# Parse arguments (but allow environment variables to override)
while [[ $# -gt 0 ]]; do
    case $1 in
        --profile)
            PROFILE_ARG="$2"
            shift 2
            ;;
        --output-dir)
            OUTPUT_DIR_ARG="$2"
            shift 2
            ;;
        --clean)
            CLEAN_ARG=true
            shift
            ;;
        --help)
            show_help
            exit 0
            ;;
        *)
            log_error "Unknown option: $1"
            show_help
            exit 1
            ;;
    esac
done

# Use argument values if provided, otherwise use environment/default values
PROFILE="${PROFILE_ARG:-$PROFILE}"
OUTPUT_DIR="${OUTPUT_DIR_ARG:-$OUTPUT_DIR}"
CLEAN="${CLEAN_ARG:-$CLEAN}"

# Validate profile
if [[ ! "$PROFILE" =~ ^(minimal|standard|full)$ ]]; then
    log_error "Invalid profile: $PROFILE. Must be minimal, standard, or full"
    exit 1
fi

log_info "Starting AlppinOS ISO build"
log_info "Profile: $PROFILE"
log_info "Output directory: $OUTPUT_DIR"

# Check if running as root (required for live-build)
if [[ $EUID -ne 0 ]]; then
    log_error "This script must be run as root (sudo)"
    exit 1
fi

# Check dependencies (real commands, not package names)
log_info "Checking dependencies..."
for cmd in lb debootstrap mksquashfs xorriso; do
    if ! command -v "$cmd" &>/dev/null; then
        log_error "Missing dependency: $cmd"
        log_info "Install with: apt-get install live-build debootstrap squashfs-tools xorriso grub-pc-bin grub-efi-amd64-bin"
        exit 1
    fi
done
log_success "All dependencies found"

# Clean if requested
if [[ "$CLEAN" == true ]]; then
    log_info "Cleaning build directory..."
    cd "$ISO_BUILD_DIR"
    lb clean --all || true
    rm -rf cache chroot binary source
    log_success "Clean completed"
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Configure package lists based on profile
cd "$ISO_BUILD_DIR"

log_info "Configuring package lists for profile: $PROFILE"

# Clean any previously copied package lists first
rm -f config/package-lists/base.list.chroot
rm -f config/package-lists/desktop.list.chroot
rm -f config/package-lists/ags.list.chroot
rm -f config/package-lists/apps.list.chroot

# Always include base
cp config/package-lists/alppinos-base.list.chroot config/package-lists/base.list.chroot

case $PROFILE in
    minimal)
        # Only base packages
        ;;
    standard)
        # Base + Desktop + AGS
        cp config/package-lists/alppinos-desktop.list.chroot config/package-lists/desktop.list.chroot
        cp config/package-lists/alppinos-ags.list.chroot config/package-lists/ags.list.chroot
        cp config/package-lists/alppinos-apps.list.chroot config/package-lists/apps.list.chroot
        ;;
    full)
        # Standard + additional packages
        cp config/package-lists/alppinos-desktop.list.chroot config/package-lists/desktop.list.chroot
        cp config/package-lists/alppinos-ags.list.chroot config/package-lists/ags.list.chroot
        cp config/package-lists/alppinos-apps.list.chroot config/package-lists/apps.list.chroot
        # Add development tools
        cat >> config/package-lists/apps.list.chroot <<'DEV_EOF'

# Development tools
git
build-essential
cmake
meson
ninja-build
pkg-config
python3
python3-pip
python3-venv
nodejs
npm
golang-go
rustc
cargo
code
vim
neovim
DEV_EOF
        ;;
esac

# Run lb config first (required before lb build)
log_info "Running lb config..."
cd "$ISO_BUILD_DIR"
log_info "Contents of config/:"
ls -la config/
if ! lb config; then
    log_error "lb config failed"
    exit 1
fi

# Build the ISO
log_info "Building ISO with live-build..."
cd "$ISO_BUILD_DIR"
log_info "Running lb build..."

# Time the build
START_TIME=$(date +%s)

if lb build; then
    END_TIME=$(date +%s)
    DURATION=$((END_TIME - START_TIME))
    log_success "ISO build completed in ${DURATION}s"
else
    END_TIME=$(date +%s)
    DURATION=$((END_TIME - START_TIME))
    log_error "ISO build failed after ${DURATION}s"
    exit 1
fi

# Find and copy the ISO
ISO_FILE=$(find "$ISO_BUILD_DIR" -name "*.iso" -type f | head -1)
if [[ -n "$ISO_FILE" && -f "$ISO_FILE" ]]; then
    TIMESTAMP=$(date +%Y%m%d-%H%M%S)
    OUTPUT_ISO="$OUTPUT_DIR/alppinos-${PROFILE}-${TIMESTAMP}.iso"
    cp "$ISO_FILE" "$OUTPUT_ISO"

    # Generate checksums with standard names
    cd "$OUTPUT_DIR"
    sha256sum "$(basename "$OUTPUT_ISO")" > SHA256SUMS
    md5sum "$(basename "$OUTPUT_ISO")" > MD5SUMS

    ISO_SIZE=$(du -h "$OUTPUT_ISO" | cut -f1)
    log_success "ISO created: $OUTPUT_ISO ($ISO_SIZE)"
    log_info "SHA256: $(cat SHA256SUMS)"
else
    log_error "ISO file not found after build"
    exit 1
fi

log_success "Build completed successfully!"