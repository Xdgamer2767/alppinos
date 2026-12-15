#!/bin/bash
# AlppinOS Package Build Script
# Builds all .deb packages in Docker containers using pbuilder

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
PACKAGES_DIR="$PROJECT_ROOT/packages"
OUTPUT_DIR="$PROJECT_ROOT/out/packages"
DISTRIBUTION="trixie"
ARCH="amd64"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log_info() { echo -e "${BLUE}[INFO]${NC} $*"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $*"; }
log_warning() { echo -e "${YELLOW}[WARNING]${NC} $*"; }
log_error() { echo -e "${RED}[ERROR]${NC} $*"; }

show_help() {
    cat <<EOF
AlppinOS Package Build Script

Usage: $0 [OPTIONS]

Options:
    --distribution DIST   Debian distribution (default: trixie)
    --arch ARCH           Architecture (default: amd64)
    --output-dir DIR      Output directory (default: ./out/packages)
    --clean               Clean build directory before building
    --help                Show this help

Packages built:
    alppinos-base
    alppinos-ags
    alppinos-desktop
    alppinos-settings
    alppinos-oobe
    alppinos-installer
    alppinos-config
    alppinos-branding
    alppinos-sddm-theme
    alppinos-lockscreen

EOF
}

# Parse arguments
CLEAN=false
while [[ $# -gt 0 ]]; do
    case $1 in
        --distribution) DISTRIBUTION="$2"; shift 2 ;;
        --arch) ARCH="$2"; shift 2 ;;
        --output-dir) OUTPUT_DIR="$2"; shift 2 ;;
        --clean) CLEAN=true; shift ;;
        --help) show_help; exit 0 ;;
        *) log_error "Unknown option: $1"; show_help; exit 1 ;;
    esac
done

# Check root
if [[ $EUID -ne 0 ]]; then
    log_error "Must run as root (sudo)"
    exit 1
fi

# Check dependencies
for cmd in pbuilder debuild debhelper lintian; do
    if ! command -v "$cmd" &>/dev/null; then
        log_error "Missing: $cmd"
        log_info "Install: apt-get install pbuilder debootstrap debhelper devscripts lintian"
        exit 1
    fi
done

mkdir -p "$OUTPUT_DIR"

# Create pbuilder base.tgz if not exists
BASETGZ="/var/cache/pbuilder/base-${DISTRIBUTION}-${ARCH}.tgz"
if [[ ! -f "$BASETGZ" || "$CLEAN" == true ]]; then
    log_info "Creating pbuilder base image for $DISTRIBUTION/$ARCH..."
    pbuilder create \
        --distribution "$DISTRIBUTION" \
        --architecture "$ARCH" \
        --components "main contrib non-free non-free-firmware" \
        --mirror "http://deb.debian.org/debian" \
        --debootstrapopts "--variant=buildd"
    log_success "Base image created"
fi

# Build function
build_package() {
    local pkg_name="$1"
    local pkg_dir="$PACKAGES_DIR/$pkg_name"

    if [[ ! -d "$pkg_dir" ]]; then
        log_warning "Package directory not found: $pkg_dir"
        return 1
    fi

    if [[ ! -f "$pkg_dir/debian/control" ]]; then
        log_warning "No debian/control in $pkg_dir"
        return 1
    fi

    log_info "Building $pkg_name..."

    cd "$pkg_dir"

    # Clean if requested
    if [[ "$CLEAN" == true ]]; then
        rm -f ../*.deb ../*.changes ../*.buildinfo ../*.dsc ../*.tar.*
        debclean 2>/dev/null || true
    fi

    # Build source package
    debuild -S -sa -uc -us

    # Build binary package with pbuilder
    local dsc_file=$(ls ../*.dsc | head -1)
    if [[ -f "$dsc_file" ]]; then
        pbuilder build \
            --distribution "$DISTRIBUTION" \
            --architecture "$ARCH" \
            --basetgz "$BASETGZ" \
            --buildresult "$OUTPUT_DIR" \
            "$dsc_file"

        # Copy results to output
        cp -f ../*.deb "$OUTPUT_DIR/" 2>/dev/null || true
        cp -f ../*.changes "$OUTPUT_DIR/" 2>/dev/null || true
        cp -f ../*.buildinfo "$OUTPUT_DIR/" 2>/dev/null || true

        log_success "$pkg_name built successfully"
    else
        log_error "Failed to create source package for $pkg_name"
        return 1
    fi
}

# Build all packages in order (dependencies first)
PACKAGES=(
    "alppinos-base"
    "alppinos-ags"
    "alppinos-desktop"
    "alppinos-config"
    "alppinos-branding"
    "alppinos-sddm-theme"
    "alppinos-lockscreen"
    "alppinos-settings"
    "alppinos-oobe"
    "alppinos-installer"
)

log_info "Building ${#PACKAGES[@]} packages..."

for pkg in "${PACKAGES[@]}"; do
    build_package "$pkg" || log_warning "Package $pkg failed, continuing..."
done

# Generate repository index
log_info "Generating APT repository index..."
cd "$OUTPUT_DIR"
apt-ftparchive packages . > Packages
gzip -9c Packages > Packages.gz
apt-ftparchive release . > Release

log_success "All packages built and repository index generated"
log_info "Output directory: $OUTPUT_DIR"
ls -la "$OUTPUT_DIR"/*.deb 2>/dev/null || log_warning "No .deb files found"