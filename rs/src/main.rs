#![windows_subsystem = "windows"]
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const BASE_ARGS: [&str; 7] = ["-all", "-prerelease", "-products", "*", "-sort", "-format", "json"];

fn names(v: &[serde_json::Value]) -> Vec<String> {
    v.iter()
        .filter(|i| i["isComplete"].as_bool() == Some(true) && i["isLaunchable"].as_bool() == Some(true))
        .filter(|i| i["productPath"].as_str().is_some_and(|p| PathBuf::from(p).is_file()))
        .map(|i| i["displayName"].as_str().unwrap_or("?").to_string())
        .collect()
}

fn main() {
    let vswhere = PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap())
        .join("Microsoft Visual Studio").join("Installer").join("vswhere.exe");
    let mut out = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();

    // Old logic (main before the fix).
    let old = Command::new(&vswhere).args(BASE_ARGS).creation_flags(CREATE_NO_WINDOW).output().unwrap();
    let old_result = serde_json::from_slice::<Vec<serde_json::Value>>(&old.stdout).map(|v| names(&v));
    writeln!(out, "OLD exit={} -> {:?}", old.status, old_result).unwrap();

    // New logic (the fix).
    let run = |utf8: bool| {
        let mut command = Command::new(&vswhere);
        command.args(BASE_ARGS);
        if utf8 { command.arg("-utf8"); }
        command.creation_flags(CREATE_NO_WINDOW).output().ok().filter(|o| o.status.success())
    };
    let new = run(true).or_else(|| run(false)).unwrap();
    let json = String::from_utf8_lossy(&new.stdout);
    let new_result = serde_json::from_str::<Vec<serde_json::Value>>(&json).map(|v| names(&v));
    writeln!(out, "NEW -> {:?}", new_result).unwrap();
}
