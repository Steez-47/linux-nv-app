//! Steam launch wrapper: `nv-control-run %command%`.
//! Reads the game's profile (by SteamAppId), exports DLSS/DRS env vars, prepends
//! wrappers (gamemoderun, mangohud, ...) and execs the real command.
//! Owner: GPT 6.2 Sol.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: nv-control-run <command> [args...]");
        std::process::exit(2);
    }
    let err = exec(&args);
    eprintln!("nv-control-run: failed to exec {}: {err}", args[0]);
    std::process::exit(127);
}

fn exec(args: &[String]) -> std::io::Error {
    use std::os::unix::process::CommandExt;
    std::process::Command::new(&args[0]).args(&args[1..]).exec()
}
