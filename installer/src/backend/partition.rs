use serde::Deserialize;
use std::path::PathBuf;

use super::{run, InstallError, Result};

pub const PASSWORD_PLACEHOLDER: &str = "$6$rounds=4096$alppinos$placeholder";

#[derive(Debug, Clone, Deserialize)]
pub struct Disk {
    #[serde(rename = "name")]
    pub name: String, // /dev/sda
    pub size: u64,    // bytes
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub rota: Option<bool>, // rotational => HDD
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub children: Vec<Partition>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Partition {
    #[serde(rename = "name")]
    pub name: String,
    pub size: u64,
    #[serde(rename = "parttype", skip_serializing_if = "Option::is_none")]
    pub part_type: Option<String>,
    #[serde(rename = "fstype", skip_serializing_if = "Option::is_none")]
    pub fs_type: Option<String>,
    #[serde(rename = "partlabel", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(rename = "mountpoint", skip_serializing_if = "Option::is_none")]
    pub mountpoint: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PartitionScheme {
    EraseDisk,
    Alongside,
    Manual,
}

impl std::fmt::Display for PartitionScheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EraseDisk => write!(f, "Erase disk"),
            Self::Alongside => write!(f, "Install alongside"),
            Self::Manual => write!(f, "Manual"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstallPlan {
    pub target_disk: String,
    pub scheme: PartitionScheme,
    pub efi: bool,
    pub esp_partition: String,
    pub root_partition: String,
    pub root_fs: String,
    pub swap_size_mib: Option<u64>,
    pub keyboard_layout: String,
    pub hostname: String,
    pub username: String,
    pub realname: String,
    pub password: String,
    pub auto_login: bool,
}

impl Default for InstallPlan {
    fn default() -> Self {
        Self {
            target_disk: String::new(),
            scheme: PartitionScheme::EraseDisk,
            efi: is_efi(),
            esp_partition: String::new(),
            root_partition: String::new(),
            root_fs: "ext4".to_string(),
            swap_size_mib: None,
            keyboard_layout: "us".to_string(),
            hostname: "alppinos".to_string(),
            username: String::new(),
            realname: String::new(),
            password: String::new(),
            auto_login: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UserConfig {
    pub username: String,
    pub realname: String,
    pub password_hash: String,
    pub auto_login: bool,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            username: "user".to_string(),
            realname: "User".to_string(),
            password_hash: PASSWORD_PLACEHOLDER.to_string(),
            auto_login: false,
        }
    }
}

/// List all block devices via lsblk --json (disks only).
pub async fn list_disks() -> Result<Vec<Disk>> {
    let out = run(
        "lsblk",
        &["--json", "--bytes", "--output", "NAME,SIZE,MODEL,SERIAL,ROTA,TYPE,CHILDREN"],
    )
    .await?;
    let parsed: LsblkOutput = serde_json::from_str(&out).map_err(|e| InstallError::Parse(format!("lsblk: {e}")))?;
    Ok(parsed
        .blockdevices
        .into_iter()
        .filter(|d| d.kind.as_deref() == Some("disk"))
        .collect())
}

#[derive(serde::Deserialize)]
struct LsblkOutput {
    blockdevices: Vec<Disk>,
}

/// Check if the machine booted in EFI mode.
pub fn is_efi() -> bool {
    std::path::Path::new("/sys/firmware/efi/efivars").exists()
}

pub fn format_size(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        format!("{:.1} GB", bytes as f64 / GIB as f64)
    } else {
        format!("{} MB", bytes / (1024 * 1024))
    }
}

pub async fn erase_disk(plan: &InstallPlan) -> Result<()> {
    let disk = &plan.target_disk;

    run("sgdisk", &["--zap-all", disk]).await?;

    if plan.efi {
        run("sgdisk", &["-n", "1:0:+512M", "-t", "1:ef00", "-c", "1:ESP", disk])
            .await?;
        run("sgdisk", &["-n", "2:0:0", "-t", "2:8300", "-c", "2:root", disk])
            .await?;
    } else {
        run("sgdisk", &["-n", "1:0:+512M", "-t", "1:8300", "-c", "1:boot", disk])
            .await?;
        run("sgdisk", &["-n", "2:0:0", "-t", "2:8300", "-c", "2:root", disk])
            .await?;
    }

    run("partprobe", &[disk]).await?;
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    let esp = if plan.efi { "/dev/sda1" } else { "/dev/sda1" };
    run("mkfs.fat", &["-F32", "-n", "ALPPINESP", esp]).await?;

    let root_part = if plan.efi { "/dev/sda2" } else { "/dev/sda2" };
    match plan.root_fs.as_str() {
        "btrfs" => run("mkfs.btrfs", &["-f", "-L", "alppinos", root_part]).await?,
        _ => run("mkfs.ext4", &["-F", "-L", "alppinos", root_part]).await?,
    }

    Ok(())
}

pub async fn mount_target(plan: &InstallPlan) -> Result<PathBuf> {
    let mnt = PathBuf::from("/mnt");
    run("mount", &["-o", "defaults", "/dev/sda2", "/mnt"]).await?;

    if plan.efi {
        let esp_dir = mnt.join("boot/efi");
        tokio::fs::create_dir_all(&esp_dir).await?;
        run("mount", &["-o", "defaults", "/dev/sda1", &esp_dir.to_string_lossy()]).await?;
    }

    Ok(mnt)
}