//! Privileged helper run via `pkexec nv-control-helper <op> <args>` for root-only
//! NVML operations (power limit, clock offsets, persistence mode).
//! MUST validate every argument strictly. Owner: Claude-2 Opus.

fn main() {
    eprintln!("nv-control-helper: not implemented");
    std::process::exit(1);
}
