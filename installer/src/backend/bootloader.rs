use std::path::Path;

use super::InstallError;

#[derive(Debug, Clone)]
pub struct BootloaderConfig {
    pub efi: bool,
    pub root_disk: String,
    pub root_partition: String,
    pub kernel: String,
    pub initrd: String,
    pub cmdline: Vec<String>,
}

impl Default for BootloaderConfig {
    fn default() -> Self {
        Self {
            efi: crate::backend::partition::is_efi(),
            root_disk: "/dev/sda".to_string(),
            root_partition: "/dev/sda2".to_string(),
            kernel: "vmlinuz".to_string(),
            initrd: "initrd.img".to_string(),
            cmdline: vec![
                "root=/dev/sda2".to_string(),
                "quiet".to_string(),
                "splash".to_string(),
                "loglevel=3".to_string(),
            ],
        }
    }
}

pub async fn install_grub(target: &Path, cfg: &BootloaderConfig) -> Result<(), InstallError> {
    if !cfg.efi {
        return Ok(());
    }

    // Write grub.cfg
    let grub_cfg = target.join("boot/grub/grub.cfg");
    let cfg_content = generate_grub_cfg(cfg);
    tokio::fs::create_dir_all(grub_cfg.parent().unwrap()).await?;
    tokio::fs::write(&grub_cfg, cfg_content).await?;

    Ok(())
}

pub fn generate_grub_cfg(cfg: &BootloaderConfig) -> String {
    let kernel_path = format!("/boot/vmlinuz-{}", cfg.kernel.trim_start_matches("vmlinuz"));
    let initrd_path = format!("/boot/initrd.img-{}", cfg.initrd.trim_start_matches("initrd.img"));

    format!(
        r#"set default=0
set timeout=5

menuentry "AlppinOS" {{
    linux {kernel_path} {cmdline}
    initrd {initrd_path}
}}

menuentry "AlppinOS (recovery mode)" {{
    linux {kernel_path} single
    initrd {initrd_path}
}}
"#,
        kernel_path = kernel_path,
        initrd_path = initrd_path,
        cmdline = cfg.cmdline.join(" "),
    )
}