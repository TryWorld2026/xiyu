//! 汐屿自己的启动品牌记录与旧版配置迁移。
//!
//! 沿用上游的配置目录是刻意的兼容选择：皮肤、页面、凭据引用和用户记录
//! 都留在原位。这里只写自己的版本标记，并在第一次接触旧配置前备份
//! `settings.txt`；不删除、不重排、不覆盖旧设置。
use std::path::{Path, PathBuf};

const MARKER: &str = "xiyu-brand.txt";
const MIGRATION_DIR: &str = "brand-migration";
const SETTINGS_BACKUP: &str = "settings-before-xiyu.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchKind {
    /// 没有旧设置，按汐屿默认值启动。
    Fresh,
    /// 发现上游/旧预览版设置，保留数据并做一次品牌迁移。
    Migrated,
    /// 已记录过汐屿品牌版本，不再显示欢迎页。
    Returning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaunchBrand {
    pub kind: LaunchKind,
    /// 旧设置是否已有可用的迁移前备份。Fresh 不需要备份，视为 true。
    pub backup_ready: bool,
}

impl LaunchBrand {
    pub fn shows_welcome(self) -> bool {
        matches!(self.kind, LaunchKind::Fresh | LaunchKind::Migrated)
    }
}

fn marker(dir: &Path) -> PathBuf {
    dir.join(MARKER)
}

fn write_marker(dir: &Path, kind: LaunchKind) -> bool {
    let origin = match kind {
        LaunchKind::Fresh => "fresh",
        LaunchKind::Migrated => "migrated",
        LaunchKind::Returning => return false,
    };
    let body = format!("version={}\norigin={origin}\n", env!("CARGO_PKG_VERSION"));
    crate::model::atomic_write(&marker(dir), body.as_bytes()).is_ok()
}

/// 在加载设置后、开始修改设置前调用。任何失败都不会阻止启动；
/// 备份失败时不写迁移标记，下次启动仍可重试，且调用方不得保存自动更新开关。
pub fn prepare_launch(dir: &Path) -> LaunchBrand {
    if marker(dir).exists() {
        return LaunchBrand { kind: LaunchKind::Returning, backup_ready: true };
    }
    let settings = dir.join("settings.txt");
    if !settings.exists() {
        let _ = write_marker(dir, LaunchKind::Fresh);
        return LaunchBrand { kind: LaunchKind::Fresh, backup_ready: true };
    }
    let backup = dir.join(MIGRATION_DIR).join(SETTINGS_BACKUP);
    let backup_ready = if backup.is_file() {
        true
    } else {
        std::fs::create_dir_all(dir.join(MIGRATION_DIR)).is_ok()
            && std::fs::read(&settings)
                .and_then(|bytes| crate::model::atomic_write(&backup, &bytes))
                .is_ok()
            && backup.is_file()
    };
    if backup_ready {
        let _ = write_marker(dir, LaunchKind::Migrated);
    }
    LaunchBrand { kind: LaunchKind::Migrated, backup_ready }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xiyu-brand-{label}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fresh_install_is_welcomed_once_without_writing_settings() {
        let dir = scratch("fresh");
        let first = prepare_launch(&dir);
        assert_eq!(first, LaunchBrand { kind: LaunchKind::Fresh, backup_ready: true });
        assert!(first.shows_welcome());
        assert!(marker(&dir).is_file());
        assert!(!dir.join("settings.txt").exists());
        assert!(!dir.join(MIGRATION_DIR).exists());
        let second = prepare_launch(&dir);
        assert_eq!(second.kind, LaunchKind::Returning);
        assert!(!second.shows_welcome());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn legacy_settings_are_backed_up_byte_for_byte_before_the_brand_marker() {
        let dir = scratch("migrate");
        let original = "skin=glass_lens\npet=1\nauto_update=1\nvisible_pages=101\n";
        std::fs::write(dir.join("settings.txt"), original).unwrap();
        let first = prepare_launch(&dir);
        assert_eq!(first, LaunchBrand { kind: LaunchKind::Migrated, backup_ready: true });
        assert!(first.shows_welcome());
        let backup = dir.join(MIGRATION_DIR).join(SETTINGS_BACKUP);
        assert_eq!(std::fs::read_to_string(backup).unwrap(), original);
        assert_eq!(std::fs::read_to_string(dir.join("settings.txt")).unwrap(), original);
        assert!(std::fs::read_to_string(marker(&dir)).unwrap().contains("origin=migrated"));
        assert_eq!(prepare_launch(&dir).kind, LaunchKind::Returning);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_unwritable_backup_keeps_legacy_settings_untouched_and_retries_later() {
        let dir = scratch("blocked");
        let original = "skin=tide\npet=0\nauto_update=1\n";
        std::fs::write(dir.join("settings.txt"), original).unwrap();
        // 让备份目标无法作为普通文件创建，模拟磁盘/权限故障。
        std::fs::create_dir_all(dir.join(MIGRATION_DIR).join(SETTINGS_BACKUP)).unwrap();
        let first = prepare_launch(&dir);
        assert_eq!(first, LaunchBrand { kind: LaunchKind::Migrated, backup_ready: false });
        assert!(!marker(&dir).exists());
        assert_eq!(std::fs::read_to_string(dir.join("settings.txt")).unwrap(), original);
        let _ = std::fs::remove_dir_all(dir);
    }
}
