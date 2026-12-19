//! 把岛仔图标作为 RT_GROUP_ICON #1 编进 exe，供 LoadImageW(hInst, 1, ...) 取用。
//! 不引入额外依赖：直接调用 Windows SDK 的 rc.exe，把 .res 交给链接器。

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 前端源码目录逐项登记给 Cargo；node_modules 与 dist 是产物，不监听。
fn watch_web(path: &Path) {
    let Ok(meta) = fs::metadata(path) else { return };
    println!("cargo:rerun-if-changed={}", path.display());
    if meta.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                watch_web(&entry.path());
            }
        }
    }
}

fn find_rc() -> Option<PathBuf> {
    let roots = [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ];
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let rc = dir.join("x64").join("rc.exe");
            if rc.exists() {
                found.push(rc);
            }
        }
    }
    found.sort();
    found.pop()
}

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/xiyu.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=DAOZAI_BUNDLED_HALO");
    println!("cargo:rustc-check-cfg=cfg(daozai_bundled_halo)");
    println!("cargo:rerun-if-env-changed=DAOZAI_BUNDLED_CPU_PROBE");
    println!("cargo:rustc-check-cfg=cfg(daozai_bundled_cpu_probe)");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var_os("CARGO_FEATURE_SETTINGS_WEB").is_some() {
        // 玻璃设置页：先构建 settings-web，再把单文件 HTML 交给 Rust include_str!。
        let web = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("settings-web");
        watch_web(&web.join("src"));
        watch_web(&web.join("scripts"));
        watch_web(&web.join("public"));
        for file in ["package.json", "pnpm-lock.yaml", "vite.config.ts", "index.html", "tsconfig.json"] {
            watch_web(&web.join(file));
        }
        println!("cargo:rerun-if-env-changed=DAOZAI_PNPM");
        let pnpm = env::var_os("DAOZAI_PNPM").map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(if cfg!(windows) { "pnpm.cmd" } else { "pnpm" })
        });
        if !web.join("node_modules/vite/package.json").exists() {
            let status = Command::new(&pnpm)
                .args(["install", "--frozen-lockfile"])
                .current_dir(&web)
                .status()
                .unwrap_or_else(|error| panic!("无法启动 pnpm 安装设置页依赖：{error}"));
            assert!(status.success(), "设置页依赖安装失败");
        }
        let status = Command::new(&pnpm)
            .args(["run", "build"])
            .current_dir(&web)
            .status()
            .unwrap_or_else(|error| panic!("无法启动设置页前端构建：{error}"));
        assert!(status.success(), "设置页前端构建失败");
        fs::copy(web.join("dist/settings.html"), out_dir.join("settings_web.html"))
            .expect("无法读取设置页内联 HTML");
    }
    if env::var_os("CARGO_FEATURE_SDK_JS").is_some() {
        println!("cargo:rerun-if-changed=vendor/xiaotang-xmas");
        let status = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", "vendor/xiaotang-xmas/build.ps1", "-OutputPath"])
            .arg(out_dir.join("daozai-christmas-desktop.exe"))
            .status()
            .expect("无法启动圣诞桌面组件构建");
        assert!(status.success(), "圣诞桌面组件构建失败");
    }
    if let Some(path) = env::var_os("DAOZAI_BUNDLED_HALO") {
        let path = PathBuf::from(path);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::copy(path, out_dir.join("daozai-halo.exe")).expect("无法内置电量组件");
        println!("cargo:rustc-cfg=daozai_bundled_halo");
    }
    if let Some(path) = env::var_os("DAOZAI_BUNDLED_CPU_PROBE") {
        let path = PathBuf::from(path);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::copy(path, out_dir.join("CpuTemperatureProbe.exe")).expect("无法内置 CPU 采集器");
        println!("cargo:rustc-cfg=daozai_bundled_cpu_probe");
    }
    let out = out_dir.join("xiyu.res");
    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe 未找到，跳过图标资源");
        return;
    };
    let status = Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&out)
        .arg("app.rc")
        .status();
    if !status.map(|s| s.success()).unwrap_or(false) {
        println!("cargo:warning=rc.exe 编译 app.rc 失败");
        return;
    }
    println!("cargo:rustc-link-arg={}", out.display());
}
