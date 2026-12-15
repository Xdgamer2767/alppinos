#!/usr/bin/env pwsh
# AlppinOS ISO Build Script (WSL-based)
# Run from PowerShell: .\scripts\build-wsl.ps1 -Profile standard

param(
    [ValidateSet('minimal', 'standard', 'full')]
    [string]$Profile = 'standard',
    [string]$OutputDir = 'out',
    [switch]$Clean
)

$ErrorActionPreference = 'Stop'

function Log-Info { param([string]$msg) Write-Host "[INFO] $msg" -ForegroundColor Cyan }
function Log-Success { param([string]$msg) Write-Host "[SUCCESS] $msg" -ForegroundColor Green }
function Log-Warning { param([string]$msg) Write-Host "[WARNING] $msg" -ForegroundColor Yellow }
function Log-Error { param([string]$msg) Write-Host "[ERROR] $msg" -ForegroundColor Red }

Log-Info "Starting AlppinOS ISO build (WSL)"
Log-Info "Profile: $Profile"
Log-Info "Output directory: $OutputDir"

# Get project root
$projectRoot = (Get-Item -Path ".\").FullName
$wslProjectPath = $projectRoot.Replace('C:\', '/mnt/c/').Replace('\', '/')
$wslOutputPath = "$wslProjectPath/$OutputDir"

Log-Info "WSL project path: $wslProjectPath"

# Create output directory
New-Item -ItemType Directory -Force -Path "$projectRoot\$OutputDir" | Out-Null

# Build script to run inside WSL
$buildScript = @"
#!/bin/bash
set -euo pipefail

PROFILE="$Profile"
CLEAN=$([ "$Clean" = "True" ] && echo "true" || echo "false")
ISO_BUILD_DIR="$wslProjectPath/iso-build/live-build"
OUTPUT_DIR="$wslOutputPath"

log_info() { echo -e "\033[0;34m[INFO]\033[0m \$*"; }
log_success() { echo -e "\033[0;32m[SUCCESS]\033[0m \$*"; }
log_error() { echo -e "\033[0;31m[ERROR]\033[0m \$*"; }

cd "\$ISO_BUILD_DIR"

# Configure package lists based on profile
log_info "Configuring package lists for profile: \$PROFILE"
cp config/package-lists/alppinos-base.list.chroot config/package-lists/base.list.chroot

case \$PROFILE in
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
if [[ "\$CLEAN" == "true" ]]; then
    log_info "Cleaning build directory..."
    lb clean --all
    rm -rf cache chroot binary source
    log_success "Clean completed"
fi

# Build the ISO
log_info "Building ISO with live-build..."
START_TIME=\$(date +%s)

if lb build; then
    END_TIME=\$(date +%s)
    DURATION=\$((END_TIME - START_TIME))
    log_success "ISO build completed in \${DURATION}s"
else
    END_TIME=\$(date +%s)
    DURATION=\$((END_TIME - START_TIME))
    log_error "ISO build failed after \${DURATION}s"
    exit 1
fi

# Find and copy the ISO
ISO_FILE=\$(find "\$ISO_BUILD_DIR" -name "*.iso" -type f | head -1)
if [[ -n "\$ISO_FILE" && -f "\$ISO_FILE" ]]; then
    TIMESTAMP=\$(date +%Y%m%d-%H%M%S)
    OUTPUT_ISO="\$OUTPUT_DIR/alppinos-\${PROFILE}-\${TIMESTAMP}.iso"
    cp "\$ISO_FILE" "\$OUTPUT_ISO"

    # Generate checksums
    cd "\$OUTPUT_DIR"
    sha256sum "\$(basename "\$OUTPUT_ISO")" > "\$(basename "\$OUTPUT_ISO").sha256"
    md5sum "\$(basename "\$OUTPUT_ISO")" > "\$(basename "\$OUTPUT_ISO").md5"

    ISO_SIZE=\$(du -h "\$OUTPUT_ISO" | cut -f1)
    log_success "ISO created: \$OUTPUT_ISO (\$ISO_SIZE)"
    log_info "SHA256: \$(cat "\$(basename "\$OUTPUT_ISO").sha256")"
else
    log_error "ISO file not found after build"
    exit 1
fi

log_success "Build completed successfully!"
"@

# Write build script to temp file in WSL
$tempScript = "/tmp/build-alppinos-\$(date +%s).sh"
wsl -d Debian -- bash -c "`$buildScript | Out-String`" 2>&1 | ForEach-Object { Write-Host $_ }

# Actually, let's write to a file first
$scriptPath = "$env:TEMP\build-alppinos-$([int][double]::Parse((Get-Date -UFormat %s))).sh"
$buildScript | Out-File -FilePath $scriptPath -Encoding utf8

# Copy to WSL
$wslScriptPath = "/tmp/build-alppinos.sh"
wsl -d Debian -- cp "/mnt/c/Users/$env:USERNAME/AppData/Local/Temp/build-alppinos-*.sh" $wslScriptPath 2>$null || wsl -d Debian -- cp "$scriptPath.Replace('C:\', '/mnt/c/').Replace('\', '/')" $wslScriptPath

# Make executable and run
wsl -d Debian -- chmod +x $wslScriptPath
Log-Info "Running build inside WSL Debian..."
wsl -d Debian -- $wslScriptPath 2>&1 | ForEach-Object { Write-Host $_ }