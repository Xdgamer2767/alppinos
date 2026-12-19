use std::path::Path;

use super::InstallError;

pub async fn unsquash_rootfs(source: &Path, target: &Path) -> Result<(), InstallError> {
    let status = tokio::process::Command::new("unsquashfs")
        .args(["-f", "-d", target.to_string_lossy().as_ref(), source.to_string_lossy().as_ref()])
        .status()
        .await?;

    if !status.success() {
        return Err(InstallError::Other("unsquashfs failed".to_string()));
    }
    Ok(())
}

pub async fn copy_kernel(_target: &Path) -> Result<(), InstallError> {
    // Kernel is copied during unsquashfs or can be symlinked
    Ok(())
}