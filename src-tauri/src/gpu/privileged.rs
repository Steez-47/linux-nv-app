//! Running root-only GPU ops through `pkexec nv-control-helper`.
//!
//! Set `NV_CONTROL_GPU_DRY_RUN=1` to run the helper with `--dry-run` and
//! without pkexec: everything is validated against the real device but nothing
//! is written (used for development/testing).

use super::ops::{BatchFile, Op};
use crate::error::{AppError, AppResult};
use parking_lot::Mutex;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::PathBuf;
use std::process::{Command, Output};

const HELPER_NAME: &str = "nv-control-helper";

/// Serialises privileged calls so the user never gets two auth prompts at once.
static LOCK: Mutex<()> = Mutex::new(());

pub fn dry_run() -> bool {
    std::env::var("NV_CONTROL_GPU_DRY_RUN").map(|v| v == "1" || v == "true").unwrap_or(false)
}

/// Installed location matched by `polkit/dev.nvcontrol.helper.policy`.
pub const SYSTEM_HELPER: &str = "/usr/libexec/nv-control/nv-control-helper";

/// Absolute path of the helper. Release builds prefer the system location (so
/// the polkit policy applies); debug builds prefer the freshly built sibling.
pub fn helper_path() -> AppResult<PathBuf> {
    let mut candidates = Vec::new();
    if !cfg!(debug_assertions) {
        candidates.push(PathBuf::from(SYSTEM_HELPER));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join(HELPER_NAME));
        // `cargo test` binaries live in target/<profile>/deps/.
        if dir.ends_with("deps")
            && let Some(up) = dir.parent()
        {
            candidates.push(up.join(HELPER_NAME));
        }
    }
    candidates.push(PathBuf::from(SYSTEM_HELPER));
    candidates.push(PathBuf::from("/usr/bin/nv-control-helper"));
    candidates.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        AppError::Unsupported(
            "The privileged helper (nv-control-helper) is missing next to the app. \
             Build it with `cargo build --bin nv-control-helper` or reinstall NV Control."
                .into(),
        )
    })
}

fn is_root() -> bool {
    std::fs::metadata("/proc/self").map(|m| m.uid() == 0).unwrap_or(false)
}

fn run_helper(args: &[String]) -> AppResult<String> {
    let helper = helper_path()?;
    let _guard = LOCK.lock();
    let output = if dry_run() {
        let mut a = vec!["--dry-run".to_string()];
        a.extend_from_slice(args);
        Command::new(&helper).args(&a).output()
    } else if is_root() {
        Command::new(&helper).args(args).output()
    } else {
        Command::new("pkexec").arg(&helper).args(args).output()
    }
    .map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::Unsupported("pkexec (polkit) is not installed; it's needed to change GPU settings.".into())
        } else {
            AppError::Io(e)
        }
    })?;
    map_output(output)
}

fn map_output(out: Output) -> AppResult<String> {
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    match out.status.code() {
        Some(0) => Ok(stdout),
        // pkexec: 126 = dialog dismissed / not authorised, 127 = could not authenticate.
        Some(126) | Some(127) => Err(AppError::Permission("Authorization was cancelled".into())),
        Some(1) | Some(3) => Err(AppError::InvalidInput(if stderr.is_empty() { stdout } else { stderr })),
        Some(code) => Err(AppError::Other(if stderr.is_empty() {
            format!("GPU helper failed (exit {code})")
        } else {
            stderr
        })),
        None => Err(AppError::Other("GPU helper was terminated by a signal".into())),
    }
}

/// Apply one op with one auth prompt.
pub fn apply_one(gpu: u32, op: Op) -> AppResult<String> {
    run_helper(&[op.name().to_string(), gpu.to_string(), op.value_string()])
}

/// Apply several ops (possibly across GPUs) with a single auth prompt.
pub fn apply_batch(ops: &[(u32, Op)]) -> AppResult<String> {
    match ops {
        [] => Ok(String::new()),
        [(gpu, op)] => apply_one(*gpu, *op),
        _ => {
            let file = BatchFile { version: 1, ops: ops.iter().map(|(g, o)| o.to_entry(*g)).collect() };
            let dir = crate::paths::data_dir();
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(format!("gpu-apply-{}.json", std::process::id()));
            let _ = std::fs::remove_file(&path);
            {
                use std::io::Write;
                let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)?;
                f.write_all(&serde_json::to_vec(&file)?)?;
            }
            let res = run_helper(&["apply-state".to_string(), path.to_string_lossy().into_owned()]);
            let _ = std::fs::remove_file(&path);
            res
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    fn out(code: i32, stderr: &str) -> Output {
        Output { status: ExitStatus::from_raw(code << 8), stdout: Vec::new(), stderr: stderr.as_bytes().to_vec() }
    }

    #[test]
    fn maps_pkexec_cancel() {
        for code in [126, 127] {
            match map_output(out(code, "")) {
                Err(AppError::Permission(m)) => assert_eq!(m, "Authorization was cancelled"),
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn maps_helper_errors() {
        assert!(matches!(map_output(out(1, "power limit 999 W outside")), Err(AppError::InvalidInput(_))));
        assert!(matches!(map_output(out(2, "nvml boom")), Err(AppError::Other(m)) if m == "nvml boom"));
        assert!(map_output(out(0, "")).is_ok());
    }
}
