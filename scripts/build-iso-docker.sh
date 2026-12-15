#!/bin/bash
# AlppinOS ISO Build Script (Docker-based)
# Usage: ./build-iso-docker.sh [--profile minimal|standard|full] [--output-dir DIR] [--clean]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ISO_BUILD_DIR="$PROJECT_ROOT/iso-build/live-build"
OUTPUT_DIR="$PROJECT_ROOT/out"
PROFILE="standard"
CLEAN=false
DOCKER_IMAGE="debian:trixie"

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
AlppinOS ISO Build Script (Docker-based)

Usage: $0 [OPTIONS]

Options:
    --profile PROFILE     Build profile: minimal, standard, full (default: standard)
    --output-dir DIR      Output directory for ISO (default: ./out)
    --clean               Clean build directory before building
    --docker-image IMAGE  Docker image to use (default: debian:trixie)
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

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --profile)
            PROFILE="$2"
            shift 2
            ;;
        --output-dir)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        --clean)
            CLEAN=true
            shift
            ;;
        --docker-image)
            DOCKER_IMAGE="$2"
            shift 2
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

# Validate profile
if [[ ! "$PROFILE" =~ ^(minimal|standard|full)$ ]]; then
    log_error "Invalid profile: $PROFILE. Must be minimal, standard, or full"
    exit 1
fi

log_info "Starting AlppinOS ISO build (Docker)"
log_info "Profile: $PROFILE"
log_info "Output directory: $OUTPUT_DIR"
log_info "Docker image: $DOCKER_IMAGE"

# Create output directory
mkdir -p "$OUTPUT_DIR"

# Build Docker image with live-build dependencies
log_info "Building Docker build environment..."
cat > /tmp/Dockerfile.alppinos-build <<'DOCKER_EOF'
FROM debian:trixie

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
    live-build \
    debootstrap \
    squashfs-tools \
    xorriso \
    grub-pc-bin \
    grub-efi-amd64-bin \
    ca-certificates \
    curl \
    gnupg \
    && rm -rf /var/lib/apt/lists/*

# Add non-root user for safety (live-build runs as root anyway)
RUN useradd -m -s /bin/bash builder

WORKDIR /build
DOCKER_EOF

docker build -t alppinos-build-env -f /tmp/Dockerfile.alppinos-build /tmp
log_success "Docker build environment ready"

# Prepare build script to run inside container
cat > /tmp/build-inside.sh <<'INNER_EOF'
#!/bin/bash
set -euo pipefail

ISO_BUILD_DIR="/build/iso-build/live-build"
OUTPUT_DIR="/build/out"
PROFILE="${PROFILE:-standard}"
CLEAN="${CLEAN:-false}"

log_info() { echo -e "\033[0;34m[INFO]\033[0m $*"; }
log_success() { echo -e "\033[0;32m[SUCCESS]\033[0m $*"; }
log_warning() { echo -e "\033[1;33m[WARNING]\033[0m $*"; }
log_error() { echo -e "\033[0;31m[ERROR]\033[0m $*"; }

cd "$ISO_BUILD_DIR"

# Configure package lists based on profile
log_info "Configuring package lists for profile: $PROFILE"

# Always include base
cp config/package-lists/alppinos-base.list.chroot config/package-lists/base.list.chroot

case $PROFILE in
    minimal)
        rm -f config/package-lists/desktop.list.chroot
        rm -f config/package-lists/ags.list.chroot
        rm -f config/package-lists/apps.list.chroot
        ;;
    standard)
        cp config/package-lists/alppinos-desktop.list.chroot config/package-lists/desktop.list.chroot
        cp config/package-lists/alppinos-ags.list.chroot config/package-lists/ags.list.chroot
        cp config/package-lists/alppinos-apps.list.chroot config/package-lists/apps.list.chroot
        ;;
    full)
        cp config/package-lists/alppinos-desktop.list.chroot config/package-lists/desktop.list.chroot
        cp config/package-lists/alppinos-ags.list.chroot config/package-lists/ags.list.chroot
        cp config/package-lists/alppinos-apps.list.chroot config/package-lists/apps.list.chroot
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

# Clean if requested
if [[ "$CLEAN" == "true" ]]; then
    log_info "Cleaning build directory..."
    lb clean --all
    rm -rf cache chroot binary source
    log_success "Clean completed"
fi

# Build the ISO
log_info "Building ISO with live-build..."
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

    # Generate checksums
    cd "$OUTPUT_DIR"
    sha256sum "$(basename "$OUTPUT_ISO")" > "$(basename "$OUTPUT_ISO").sha256"
    md5sum "$(basename "$OUTPUT_ISO")" > "$(basename "$OUTPUT_ISO").md5"

    ISO_SIZE=$(du -h "$OUTPUT_ISO" | cut -f1)
    log_success "ISO created: $OUTPUT_ISO ($ISO_SIZE)"
    log_info "SHA256: $(cat "$(basename "$OUTPUT_ISO").sha256")"
else
    log_error "ISO file not found after build"
    exit 1
fi

log_success "Build completed successfully!"
INNER_EOF

chmod +x /tmp/build-inside.sh

# Run build in Docker container
log_info "Starting Docker container for ISO build..."
docker run --rm \
    --privileged \
    -v "$PROJECT_ROOT:/build" \
    -v /tmp/build-inside.sh:/build-inside.sh \
    -e PROFILE="$PROFILE" \
    -e CLEAN="$CLEAN" \
    alppinos-build-env \
    /build-inside.sh

log_success "Docker build completed!"