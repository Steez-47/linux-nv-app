//! Steam launch wrapper for the NV Control launch profiles.

fn main() {
    std::process::exit(nv_control_lib::games::run_launcher(
        std::env::args_os().skip(1).collect(),
    ));
}
