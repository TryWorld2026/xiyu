//! 汐光稳定性护栏：玻璃透镜依赖 Direct3D 12 透明交换链，驱动或桌面合成器
//! 尚未稳定时，上游会在首帧前反复重载进程。这里只记录最近几次带透镜的
//! 启动时间，不推断崩溃原因；短时间内连续启动仍没稳定，就自动回退到
//! 原生绘制的汐光，让用户至少看到一个可操作的岛。

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_RAPID_STARTS: usize = 3;
pub const RAPID_WINDOW_MS: u64 = 60_000;

fn ledger_path() -> PathBuf {
    crate::model::config_dir().join("lens-starts.txt")
}

/// 当前 Unix 毫秒。只用于同一台机器上的启动间隔，不用于排序或加密。
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}

/// 记一次透镜启动。返回 true 表示窗口内已达阈值，调用方应回退到安全皮肤。
pub fn record_start(now_ms: u64) -> bool {
    record_start_at(&ledger_path(), now_ms)
}

fn record_start_at(path: &Path, now_ms: u64) -> bool {
    let mut recent = fs::read_to_string(path)
        .ok()
        .map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("start="))
                .filter_map(|value| value.trim().parse::<u64>().ok())
                .filter(|stamp| now_ms.saturating_sub(*stamp) <= RAPID_WINDOW_MS)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    recent.push(now_ms);
    recent.sort_unstable();
    if recent.len() >= MAX_RAPID_STARTS {
        // 清零后用户以后仍可重新尝试；回退不是永久禁用。
        let _ = fs::remove_file(path);
        return true;
    }
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let body = recent
        .iter()
        .map(|stamp| format!("start={stamp}\n"))
        .collect::<String>();
    // 写不进去时不能把一次未知状态误判为连续失败。
    let _ = fs::write(path, body);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("xiyu-lens-guard-{}-{name}", std::process::id()))
    }

    #[test]
    fn third_rapid_start_falls_back_and_clears_the_ledger() {
        let path = scratch("rapid");
        let _ = fs::remove_file(&path);
        assert!(!record_start_at(&path, 10_000));
        assert!(!record_start_at(&path, 20_000));
        assert!(record_start_at(&path, 30_000));
        assert!(!path.exists(), "回退后必须清零，之后还能重新尝试");
        assert!(!record_start_at(&path, 31_000), "清零后的首次尝试不应立刻再次回退");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn spaced_restarts_do_not_trip_the_guard() {
        let path = scratch("spaced");
        let _ = fs::remove_file(&path);
        assert!(!record_start_at(&path, 10_000));
        assert!(!record_start_at(&path, 80_000));
        assert!(!record_start_at(&path, 150_000));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupt_ledger_is_ignored_instead_of_triggering_fallback() {
        let path = scratch("corrupt");
        let _ = fs::write(&path, "not a ledger\nstart=nope\n");
        assert!(!record_start_at(&path, 50_000));
        let _ = fs::remove_file(&path);
    }
}
