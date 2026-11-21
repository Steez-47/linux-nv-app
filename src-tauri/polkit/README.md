# Polkit policy for `nv-control-helper`

Root-only GPU operations (power limit, clock offsets/locks, fan control,
persistence mode, PowerMizer) are executed by the small helper binary
`nv-control-helper`, launched as:

```
pkexec <absolute path>/nv-control-helper <op> <gpu-index> <value>
pkexec <absolute path>/nv-control-helper apply-state <absolute-json-file>
```

The helper whitelists op names, accepts only plain decimal integers (or a fixed
set of words), and range-checks every value against the limits NVML reports
before writing anything. `--dry-run` validates without writing (and without
needing root).

## Without the policy (development)

Nothing to install: pkexec falls back to the generic
`org.freedesktop.policykit.exec` action and asks for the admin password on every
change. The app looks for the helper next to its own executable, so build it:

```bash
cargo build --manifest-path src-tauri/Cargo.toml --bin nv-control-helper
```

Set `NV_CONTROL_GPU_DRY_RUN=1` when running the app to exercise the whole write
path without touching the hardware (helper runs with `--dry-run`, no pkexec).

## Installing the policy (packaged builds)

The policy's `org.freedesktop.policykit.exec.path` annotation must match the
helper's installed path exactly. Install it at `/usr/libexec/nv-control/nv-control-helper`.

```bash
sudo install -Dm755 target/release/nv-control-helper /usr/libexec/nv-control/nv-control-helper
sudo install -Dm644 src-tauri/polkit/dev.nvcontrol.helper.policy \
     /usr/share/polkit-1/actions/dev.nvcontrol.helper.policy
```

With the policy installed, the prompt reads "Change NVIDIA GPU settings" and the
authorization is kept for a few minutes (`auth_admin_keep`) for the active
session. If you install the helper elsewhere, edit the `exec.path` annotation
to match.

Lookup order: release builds use `/usr/libexec/nv-control/nv-control-helper`
first (so the policy applies), then the binary next to the main executable,
then `/usr/bin/nv-control-helper`. Debug builds prefer the sibling binary in
`target/debug/` (generic pkexec prompt).

Uninstall: remove both files.
