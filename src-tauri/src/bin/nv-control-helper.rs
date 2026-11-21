//! Privileged helper run via `pkexec nv-control-helper <op> <gpu> <value>` for
//! root-only NVML operations (power limit, clock offsets/locks, fans,
//! persistence, PowerMizer). Owner: gpu module.
//!
//! Usage:
//!   nv-control-helper [--dry-run] <op> <gpu-index> <value>
//!   nv-control-helper [--dry-run] apply-state <absolute-json-file>
//!   nv-control-helper --list-ops
//!
//! Every argument is validated strictly: op names are whitelisted, numbers must
//! be plain decimal integers, and values are range-checked against the limits
//! NVML reports for the device *before* anything is written. `--dry-run` does
//! all validation (reads only, no root needed) and prints what would happen.
//!
//! Exit codes: 0 ok, 1 invalid input / out of range, 2 NVML failure, 3 usage.

#[path = "../gpu/ops.rs"]
#[allow(dead_code)]
mod ops;

use nvml_wrapper::Nvml;
use ops::Op;
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::process::ExitCode;

const EXIT_INVALID: u8 = 1;
const EXIT_NVML: u8 = 2;
const EXIT_USAGE: u8 = 3;

struct Failure(u8, String);

fn usage() -> Failure {
    Failure(
        EXIT_USAGE,
        format!(
            "usage: nv-control-helper [--dry-run] <op> <gpu-index> <value>\n       \
             nv-control-helper [--dry-run] apply-state <absolute-json-file>\nops: {}",
            Op::NAMES.join(", ")
        ),
    )
}

fn main() -> ExitCode {
    // pkexec already sanitises the environment; drop anything that could
    // influence library loading anyway.
    for var in ["LD_PRELOAD", "LD_LIBRARY_PATH"] {
        if std::env::var_os(var).is_some() {
            // SAFETY: single-threaded at this point.
            unsafe { std::env::remove_var(var) };
        }
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure(code, msg)) => {
            eprintln!("{msg}");
            ExitCode::from(code)
        }
    }
}

fn run(args: &[String]) -> Result<(), Failure> {
    let (dry_run, rest) = match args.first().map(String::as_str) {
        Some("--dry-run") => (true, &args[1..]),
        _ => (false, args),
    };
    let plan: Vec<(u32, Op)> = match rest {
        [flag] if flag == "--list-ops" => {
            println!("{}", Op::NAMES.join("\n"));
            return Ok(());
        }
        [cmd, file] if cmd == "apply-state" => read_batch(file)?,
        [op, gpu, value] => {
            let gpu = ops::parse_gpu(gpu).map_err(|e| Failure(EXIT_INVALID, e))?;
            let op = Op::parse(op, value).map_err(|e| Failure(EXIT_INVALID, e))?;
            vec![(gpu, op)]
        }
        _ => return Err(usage()),
    };

    let nvml = Nvml::init()
        .or_else(|_| Nvml::builder().lib_path(std::ffi::OsStr::new("libnvidia-ml.so.1")).init())
        .map_err(|e| Failure(EXIT_NVML, format!("cannot initialise NVML: {e}")))?;
    let count = nvml.device_count().map_err(|e| Failure(EXIT_NVML, format!("NVML: {e}")))?;

    // Validate everything first so a batch is all-or-nothing on bad input.
    for (gpu, op) in &plan {
        if *gpu >= count {
            return Err(Failure(EXIT_INVALID, format!("GPU index {gpu} does not exist ({count} GPU(s) present)")));
        }
        let d = nvml.device_by_index(*gpu).map_err(|e| Failure(EXIT_NVML, format!("GPU {gpu}: {e}")))?;
        op.validate(&d).map_err(|e| Failure(EXIT_INVALID, format!("GPU {gpu}: {e}")))?;
    }

    let mut errors = Vec::new();
    for (gpu, op) in &plan {
        let line = format!("gpu {gpu}: {} {}", op.name(), op.value_string());
        if dry_run {
            println!("dry-run: would apply {line}");
            continue;
        }
        let mut d = nvml.device_by_index(*gpu).map_err(|e| Failure(EXIT_NVML, format!("GPU {gpu}: {e}")))?;
        match op.apply(&mut d) {
            Ok(()) => println!("ok: {line}"),
            // Keep going so one unsupported op doesn't block the rest of a batch.
            Err(e) => errors.push(format!("GPU {gpu}: {e}")),
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(Failure(EXIT_NVML, errors.join("\n"))) }
}

/// Read a batch file safely: absolute, regular file (no symlinks), small, and
/// owned by the user who invoked pkexec (so root never reads files the caller
/// couldn't have written themselves).
fn read_batch(file: &str) -> Result<Vec<(u32, Op)>, Failure> {
    let inv = |m: String| Failure(EXIT_INVALID, m);
    let path = Path::new(file);
    if !path.is_absolute() {
        return Err(inv(format!("batch file path must be absolute: {file}")));
    }
    // Open without following symlinks, then validate the *opened* file (fstat),
    // so the checks and the read refer to the same inode.
    let fh = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK)
        .open(path)
        .map_err(|e| inv(format!("cannot open {file}: {e}")))?;
    let meta = fh.metadata().map_err(|e| inv(format!("cannot stat {file}: {e}")))?;
    if !meta.file_type().is_file() {
        return Err(inv(format!("{file} is not a regular file")));
    }
    if meta.len() > ops::MAX_BATCH_BYTES {
        return Err(inv(format!("{file} is too large")));
    }
    let caller_uid = std::env::var("PKEXEC_UID")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(current_uid);
    if meta.uid() != caller_uid {
        return Err(inv(format!("{file} must be owned by the calling user (uid {caller_uid})")));
    }
    if meta.mode() & 0o022 != 0 {
        return Err(inv(format!("{file} must not be group/world writable")));
    }
    let mut body = String::new();
    fh.take(ops::MAX_BATCH_BYTES + 1)
        .read_to_string(&mut body)
        .map_err(|e| inv(format!("cannot read {file}: {e}")))?;
    ops::parse_batch(&body).map_err(inv)
}

fn current_uid() -> u32 {
    std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(u32::MAX)
}
