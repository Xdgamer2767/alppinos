use std::path::Path;

use super::InstallError;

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
            password_hash: super::partition::PASSWORD_PLACEHOLDER.to_string(),
            auto_login: false,
        }
    }
}

pub async fn configure_fstab(target: &Path, _scheme: &str) -> Result<(), InstallError> {
    let fstab = target.join("etc/fstab");
    tokio::fs::write(
        &fstab,
        r#"# /etc/fstab: static file system information.
#
# <file system>  <mount point>  <type>  <options>  <dump>  <pass>

LABEL=alppinos / ext4 defaults 0 1
LABEL=ALPPINESP /boot vfat umask=0077 0 2
/swapfile none swap sw 0 0
"#,
    )
    .await?;
    Ok(())
}

pub async fn set_hostname(target: &Path, hostname: &str) -> Result<(), InstallError> {
    tokio::fs::write(target.join("etc/hostname"), format!("{hostname}\n")).await?;
    Ok(())
}

pub async fn set_locale(target: &Path) -> Result<(), InstallError> {
    // Write locale.gen directly in target
    let locale_gen = target.join("etc/locale.gen");
    tokio::fs::write(&locale_gen, "en_US.UTF-8 UTF-8\nes_ES.UTF-8 UTF-8\n").await?;
    Ok(())
}

pub async fn add_user(target: &Path, config: &UserConfig) -> Result<(), InstallError> {
    // Create user home directory
    let home = target.join(format!("/home/{}", config.username));
    tokio::fs::create_dir_all(&home).await?;

    // Create passwd entry
    let passwd = target.join("etc/passwd");
    let passwd_content = tokio::fs::read_to_string(&passwd).await.unwrap_or_default();
    if !passwd_content.contains(&config.username) {
        tokio::fs::write(
            &passwd,
            format!(
                "{}\n{}",
                passwd_content,
                format!("{}:x:1000:1000:{}/{}:/home/{}:/bin/bash",
                    config.username,
                    config.realname,
                    config.username,
                    config.username,
                    config.username
                )
            ),
        )
        .await?;
    }

    // Create shadow entry
    let shadow = target.join("etc/shadow");
    let shadow_content = tokio::fs::read_to_string(&shadow).await.unwrap_or_default();
    if !shadow_content.contains(&config.username) {
        tokio::fs::write(
            &shadow,
            format!(
                "{}\n{}",
                shadow_content,
                format!("{}:{}:0:99999:7:::",
                    config.username,
                    config.password_hash
                )
            ),
        )
        .await?;
    }

    // Create sudoers entry
    let sudoers = target.join("etc/sudoers.d/alppinos");
    tokio::fs::write(sudoers, "ALL=(ALL) NOPASSWD:ALL").await?;

    Ok(())
}

pub async fn configure_system(target: &Path, config: &UserConfig, hostname: &str) -> Result<(), InstallError> {
    set_hostname(target, hostname).await?;
    set_locale(target).await?;
    configure_fstab(target, "gpt").await?;
    add_user(target, config).await?;
    Ok(())
}