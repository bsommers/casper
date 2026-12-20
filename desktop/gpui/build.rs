use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }

    #[cfg(unix)]
    ensure_xkbcommon_x11_link();
}

#[cfg(unix)]
fn ensure_xkbcommon_x11_link() {
    if pkg_config_has("xkbcommon-x11") {
        return;
    }

    let mut search_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(lib_path) = env::var("LIBRARY_PATH") {
        for entry in env::split_paths(&lib_path) {
            if !entry.as_os_str().is_empty() {
                search_dirs.push(entry);
            }
        }
    }
    for dir in [
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/usr/lib64",
        "/usr/lib",
        "/lib/x86_64-linux-gnu",
        "/lib/aarch64-linux-gnu",
        "/usr/local/lib",
    ] {
        search_dirs.push(PathBuf::from(dir));
    }

    if search_dirs
        .iter()
        .any(|dir| dir.join("libxkbcommon-x11.so").exists())
    {
        return;
    }

    let runtime_so = search_dirs
        .iter()
        .map(|dir| dir.join("libxkbcommon-x11.so.0"))
        .find(|p| p.exists())
        .or_else(find_via_ldconfig);

    let Some(target) = runtime_so else {
        return;
    };

    let Ok(out_dir_str) = env::var("OUT_DIR") else {
        return;
    };
    let out_dir = PathBuf::from(out_dir_str);
    let link_path = out_dir.join("libxkbcommon-x11.so");

    if let Ok(existing) = std::fs::read_link(&link_path) {
        if existing == target {
            println!("cargo:rustc-link-search=native={}", out_dir.display());
            return;
        }
    }
    let _ = std::fs::remove_file(&link_path);
    if std::os::unix::fs::symlink(&target, &link_path).is_ok() {
        println!("cargo:rustc-link-search=native={}", out_dir.display());
    }
}

#[cfg(unix)]
fn pkg_config_has(pkg: &str) -> bool {
    Command::new("pkg-config")
        .args(["--exists", pkg])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(unix)]
fn find_via_ldconfig() -> Option<PathBuf> {
    for bin in ["ldconfig", "/sbin/ldconfig", "/usr/sbin/ldconfig"] {
        let Ok(out) = Command::new(bin).arg("-p").output() else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("libxkbcommon-x11.so.0 ") {
                if let Some((_, rhs)) = trimmed.split_once("=>") {
                    let path = Path::new(rhs.trim());
                    if path.exists() {
                        return Some(path.to_path_buf());
                    }
                }
            }
        }
    }
    None
}
