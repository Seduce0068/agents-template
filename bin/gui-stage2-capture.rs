#!/usr/bin/env rust-script
//! Capture a screenshot of a GUI app inside an isolated headless sway compositor
//! without stealing focus, cursor, selection, or clipboard from the user's desktop.
//!
//! ```cargo
//! [package]
//! edition = "2021"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use std::env;
use std::fs;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SHM_REDIRECT_C: &str = r#"#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <unistd.h>

static const char *shm_base(void) {
  return getenv("WAYLAND_STAGE2_SHM_DIR");
}

int shm_open(const char *name, int oflag, mode_t mode) {
  const char *dir = shm_base();
  if (!dir || !name) {
    int (*real_fn)(const char *, int, mode_t) = dlsym(RTLD_NEXT, "shm_open");
    return real_fn(name, oflag, mode);
  }
  while (*name == '/') {
    name++;
  }
  char path[4096];
  int n = snprintf(path, sizeof(path), "%s/%s", dir, name);
  if (n < 0 || (size_t)n >= sizeof(path)) {
    return -1;
  }
  return open(path, oflag | O_CLOEXEC, mode);
}

int shm_unlink(const char *name) {
  const char *dir = shm_base();
  if (!dir || !name) {
    int (*real_fn)(const char *) = dlsym(RTLD_NEXT, "shm_unlink");
    return real_fn(name);
  }
  while (*name == '/') {
    name++;
  }
  char path[4096];
  int n = snprintf(path, sizeof(path), "%s/%s", dir, name);
  if (n < 0 || (size_t)n >= sizeof(path)) {
    return -1;
  }
  return unlink(path);
}
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShmMode {
    Auto,
    On,
    Off,
}

struct Config {
    output: PathBuf,
    width: u32,
    height: u32,
    scale: String,
    delay_secs: f64,
    socket_wait_secs: u64,
    tree_out: Option<PathBuf>,
    log_dir: Option<PathBuf>,
    shm_mode: ShmMode,
    verbose: bool,
    cmd: Vec<String>,
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct ChildGuard(Option<Child>);

impl ChildGuard {
    fn new(child: Child) -> Self {
        Self(Some(child))
    }

    fn is_alive(&mut self) -> bool {
        match self.0.as_mut() {
            Some(c) => matches!(c.try_wait(), Ok(None)),
            None => false,
        }
    }

    fn terminate(&mut self) {
        if let Some(mut c) = self.0.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        self.terminate();
    }
}

fn usage() {
    eprintln!(
        "Usage: gui-stage2-capture.rs --output <png> [options] -- <command> [args...]\n\
\n\
Options:\n\
  --output <path>       Output PNG path (required)\n\
  --width <px>          HEADLESS-1 output width (default: 1280)\n\
  --height <px>         HEADLESS-1 output height (default: 900)\n\
  --scale <factor>      HEADLESS-1 output scale (default: 1)\n\
  --delay <secs>        Seconds to wait after launching app before capture (default: 4)\n\
  --socket-wait <secs>  Seconds to wait for isolated Wayland socket (default: 5)\n\
  --tree-out <path>     Save `swaymsg -t get_tree` JSON to path\n\
  --log-dir <dir>       Save sway.log and app.log into dir\n\
  --shm-redirect        Force LD_PRELOAD shm_open redirect into temp dir\n\
  --no-shm-redirect     Disable shm_open redirect even if /dev/shm is not writable\n\
  --verbose             Print progress messages to stderr\n\
  -h, --help            Show this help message"
    );
}

fn next_val(args: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn parse_args() -> Result<Option<Config>, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut output: Option<PathBuf> = None;
    let mut width: u32 = 1280;
    let mut height: u32 = 900;
    let mut scale = String::from("1");
    let mut delay_secs: f64 = 4.0;
    let mut socket_wait_secs: u64 = 5;
    let mut tree_out: Option<PathBuf> = None;
    let mut log_dir: Option<PathBuf> = None;
    let mut shm_mode = ShmMode::Auto;
    let mut verbose = false;
    let mut cmd: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--output" => output = Some(PathBuf::from(next_val(&args, &mut i, "--output")?)),
            "--width" => {
                let v = next_val(&args, &mut i, "--width")?;
                width = v.parse().map_err(|_| format!("invalid --width: {v}"))?;
            }
            "--height" => {
                let v = next_val(&args, &mut i, "--height")?;
                height = v.parse().map_err(|_| format!("invalid --height: {v}"))?;
            }
            "--scale" => scale = next_val(&args, &mut i, "--scale")?,
            "--delay" => {
                let v = next_val(&args, &mut i, "--delay")?;
                delay_secs = v.parse().map_err(|_| format!("invalid --delay: {v}"))?;
                if !delay_secs.is_finite() || delay_secs < 0.0 {
                    return Err(format!("invalid --delay: {v}"));
                }
            }
            "--socket-wait" => {
                let v = next_val(&args, &mut i, "--socket-wait")?;
                socket_wait_secs = v
                    .parse()
                    .map_err(|_| format!("invalid --socket-wait: {v}"))?;
            }
            "--tree-out" => tree_out = Some(PathBuf::from(next_val(&args, &mut i, "--tree-out")?)),
            "--log-dir" => log_dir = Some(PathBuf::from(next_val(&args, &mut i, "--log-dir")?)),
            "--shm-redirect" => shm_mode = ShmMode::On,
            "--no-shm-redirect" => shm_mode = ShmMode::Off,
            "--verbose" => verbose = true,
            "-h" | "--help" => {
                usage();
                return Ok(None);
            }
            "--" => {
                cmd = args[i + 1..].to_vec();
                break;
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }

    let output = output.ok_or_else(|| "--output is required".to_string())?;
    if cmd.is_empty() {
        return Err("-- <command> [args...] is required".to_string());
    }

    Ok(Some(Config {
        output,
        width,
        height,
        scale,
        delay_secs,
        socket_wait_secs,
        tree_out,
        log_dir,
        shm_mode,
        verbose,
        cmd,
    }))
}

fn find_in_path(bin: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&paths).any(|dir| {
        let p = dir.join(bin);
        fs::metadata(&p)
            .map(|m| m.is_file() && (m.permissions().mode() & 0o111 != 0))
            .unwrap_or(false)
    })
}

fn make_temp_dir() -> Result<PathBuf, String> {
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = PathBuf::from(format!("/tmp/wayland-stage2.{pid}.{nanos}"));
    fs::create_dir(&path).map_err(|e| format!("failed to create temp dir: {e}"))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("failed to chmod temp dir: {e}"))?;
    Ok(path)
}

fn is_shm_writable() -> bool {
    let pid = std::process::id();
    let probe = PathBuf::from(format!("/dev/shm/.gui-stage2-probe.{pid}"));
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn compile_shm_shim(work_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    if !find_in_path("cc") {
        return Err(
            "/dev/shm is not writable and `cc` is missing for shm_open redirect".to_string(),
        );
    }
    let shm_dir = work_dir.join("shm");
    fs::create_dir(&shm_dir).map_err(|e| format!("failed to create shm dir: {e}"))?;
    fs::set_permissions(&shm_dir, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("failed to chmod shm dir: {e}"))?;

    let c_path = work_dir.join("shm_redirect.c");
    let so_path = work_dir.join("shm_redirect.so");
    fs::write(&c_path, SHM_REDIRECT_C).map_err(|e| format!("failed to write shm shim: {e}"))?;

    let status = Command::new("cc")
        .env("TMPDIR", work_dir)
        .args(["-shared", "-fPIC", "-O2", "-o"])
        .arg(&so_path)
        .arg(&c_path)
        .arg("-ldl")
        .status()
        .map_err(|e| format!("failed to invoke cc: {e}"))?;
    if !status.success() {
        return Err(format!("cc failed compiling shm shim: {status}"));
    }
    Ok((so_path, shm_dir))
}

fn find_wayland_socket(runtime_dir: &Path) -> Option<String> {
    let entries = fs::read_dir(runtime_dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if !name_str.starts_with("wayland-") {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            if meta.file_type().is_socket() {
                return Some(name_str.to_string());
            }
        }
    }
    None
}

fn ensure_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
        }
    }
    Ok(())
}

fn run_inner(cfg: &Config) -> Result<(), String> {
    let runtime_dir = PathBuf::from(
        env::var("XDG_RUNTIME_DIR").map_err(|_| "XDG_RUNTIME_DIR missing in inner mode")?,
    );
    let sway_conf = PathBuf::from(
        env::var("GUI_STAGE2_SWAY_CONF").map_err(|_| "GUI_STAGE2_SWAY_CONF missing")?,
    );
    let sway_log =
        PathBuf::from(env::var("GUI_STAGE2_SWAY_LOG").map_err(|_| "GUI_STAGE2_SWAY_LOG missing")?);
    let app_log =
        PathBuf::from(env::var("GUI_STAGE2_APP_LOG").map_err(|_| "GUI_STAGE2_APP_LOG missing")?);

    let sway_out = fs::File::create(&sway_log).map_err(|e| format!("create sway.log: {e}"))?;
    let sway_err = sway_out
        .try_clone()
        .map_err(|e| format!("clone sway.log: {e}"))?;
    let mut sway = ChildGuard::new(
        Command::new("sway")
            .arg("-c")
            .arg(&sway_conf)
            .stdout(Stdio::from(sway_out))
            .stderr(Stdio::from(sway_err))
            .spawn()
            .map_err(|e| format!("failed to spawn sway: {e}"))?,
    );

    let deadline = Instant::now() + Duration::from_secs(cfg.socket_wait_secs);
    let socket = loop {
        if let Some(sock) = find_wayland_socket(&runtime_dir) {
            break sock;
        }
        if !sway.is_alive() {
            return Err("sway exited before creating a Wayland socket".to_string());
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "isolated Wayland socket did not appear within {}s",
                cfg.socket_wait_secs
            ));
        }
        thread::sleep(Duration::from_millis(100));
    };

    let app_out = fs::File::create(&app_log).map_err(|e| format!("create app.log: {e}"))?;
    let app_err = app_out
        .try_clone()
        .map_err(|e| format!("clone app.log: {e}"))?;
    let mut app = ChildGuard::new(
        Command::new(&cfg.cmd[0])
            .args(&cfg.cmd[1..])
            .env("WAYLAND_DISPLAY", &socket)
            .stdout(Stdio::from(app_out))
            .stderr(Stdio::from(app_err))
            .spawn()
            .map_err(|e| format!("failed to spawn target command: {e}"))?,
    );

    thread::sleep(Duration::from_secs_f64(cfg.delay_secs));
    if !app.is_alive() {
        return Err("target command exited before screenshot capture".to_string());
    }

    if let Some(tree_out) = &cfg.tree_out {
        if find_in_path("swaymsg") {
            ensure_parent(tree_out)?;
            if let Ok(out) = Command::new("swaymsg")
                .env("WAYLAND_DISPLAY", &socket)
                .args(["-t", "get_tree"])
                .output()
            {
                let _ = fs::write(tree_out, out.stdout);
            }
        }
    }

    let status = Command::new("grim")
        .env("WAYLAND_DISPLAY", &socket)
        .args(["-o", "HEADLESS-1"])
        .arg(&cfg.output)
        .status()
        .map_err(|e| format!("failed to run grim: {e}"))?;
    if !status.success() {
        return Err(format!("grim failed: {status}"));
    }

    app.terminate();
    sway.terminate();
    Ok(())
}

fn run() -> Result<(), String> {
    let Some(cfg) = parse_args()? else {
        return Ok(());
    };

    if env::var_os("GUI_STAGE2_INNER").is_some() {
        return run_inner(&cfg);
    }

    for bin in ["sway", "grim", "dbus-run-session"] {
        if !find_in_path(bin) {
            return Err(format!("required command not found: {bin}"));
        }
    }

    ensure_parent(&cfg.output)?;
    if let Some(log_dir) = &cfg.log_dir {
        fs::create_dir_all(log_dir)
            .map_err(|e| format!("failed to create log dir {}: {e}", log_dir.display()))?;
    }

    let work_dir = make_temp_dir()?;
    let _guard = TempDirGuard(work_dir.clone());
    let runtime_dir = work_dir.join("runtime");
    fs::create_dir(&runtime_dir).map_err(|e| format!("failed to create runtime dir: {e}"))?;
    fs::set_permissions(&runtime_dir, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("failed to chmod runtime dir: {e}"))?;

    let use_shm_shim = match cfg.shm_mode {
        ShmMode::On => true,
        ShmMode::Off => false,
        ShmMode::Auto => !is_shm_writable(),
    };
    let shm_shim = if use_shm_shim {
        let (so_path, shm_dir) = compile_shm_shim(&work_dir)?;
        if cfg.verbose {
            eprintln!(
                "[gui-stage2-capture] enabled temporary shm_open redirect inside {}",
                shm_dir.display()
            );
        }
        Some((so_path, shm_dir))
    } else {
        None
    };

    let sway_conf = work_dir.join("sway.conf");
    fs::write(
        &sway_conf,
        format!(
            "output HEADLESS-1 resolution {}x{} scale {}\ndefault_border none\n",
            cfg.width, cfg.height, cfg.scale
        ),
    )
    .map_err(|e| format!("failed to write sway.conf: {e}"))?;

    let (sway_log, app_log) = match &cfg.log_dir {
        Some(dir) => (dir.join("sway.log"), dir.join("app.log")),
        None => (work_dir.join("sway.log"), work_dir.join("app.log")),
    };

    if cfg.verbose {
        eprintln!(
            "[gui-stage2-capture] starting isolated headless sway ({}x{} scale {})",
            cfg.width, cfg.height, cfg.scale
        );
    }

    let self_exe = env::current_exe().map_err(|e| format!("failed to locate current_exe: {e}"))?;
    let mut inner_cmd = Command::new("dbus-run-session");
    inner_cmd
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env("XDG_RUNTIME_DIR", &runtime_dir)
        .env("WLR_BACKENDS", "headless")
        .env("WLR_LIBINPUT_NO_DEVICES", "1")
        .env("GUI_STAGE2_INNER", "1")
        .env("GUI_STAGE2_SWAY_CONF", &sway_conf)
        .env("GUI_STAGE2_SWAY_LOG", &sway_log)
        .env("GUI_STAGE2_APP_LOG", &app_log);
    if let Some((so_path, shm_dir)) = shm_shim {
        inner_cmd
            .env("LD_PRELOAD", so_path)
            .env("WAYLAND_STAGE2_SHM_DIR", shm_dir);
    }
    inner_cmd.arg("--").arg(self_exe).args(env::args().skip(1));

    let status = inner_cmd
        .status()
        .map_err(|e| format!("failed to run dbus-run-session: {e}"))?;
    if !status.success() {
        return Err(format!("isolated capture failed: {status}"));
    }

    if cfg.verbose {
        eprintln!("[gui-stage2-capture] captured {}", cfg.output.display());
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}
