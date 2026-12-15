<img src="assets/icon.svg" width="64" height="64" alt="">

# NV Control

An independent NVIDIA control panel for Linux. Watch GPU usage, temperatures, power
and VRAM in real time, tune supported hardware, and manage DLSS profiles and
graphics settings for your games.

**[Download the latest Linux release](https://github.com/Steez-47/linux-nv-app/releases/latest)** ·
[Installation](#installation) · [Updates](#updates) · [Build from source](#build-from-source)

![NV Control dashboard with sample GPU readings](ui/screenshots/dashboard-dark-1200x780.png)

## Installation

Choose one package for **x86-64 Linux**. Live hardware readings require the
NVIDIA driver with NVML. Available controls depend on the GPU, driver and desktop
session. Run the app as your normal user. Privileged GPU changes use polkit.

| Package | Best for | Install |
| --- | --- | --- |
| AppImage | A portable copy in a writable folder | Make the downloaded file executable, then open it. |
| DEB | Ubuntu and Debian with WebKitGTK 4.1 | Open the file with your software manager or run `sudo apt install ./nv-control_0.0.2_amd64.deb`. |
| RPM | Fedora with WebKitGTK 4.1 | Verify the release key below, then install with DNF. |

### Fedora

Download the RPM and `nv-control-rpm.asc` from the same release. Check the
public key fingerprint before importing it.

```text
EE7E 14C9 5DF6 8C7F FB96  9EAA 6E3E 3651 A481 872F
```

```sh
gpg --show-keys --fingerprint nv-control-rpm.asc
sudo rpmkeys --import nv-control-rpm.asc
sudo dnf install ./nv-control-0.0.2-1.x86_64.rpm
```

The same key signs `SHA256SUMS.asc`. To verify any download, import the checked
public key into GnuPG, verify the signature and check the downloaded package
against the signed list.

```sh
gpg --import nv-control-rpm.asc
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

## Updates

**Coming from v0.0.1?** Install v0.0.2 manually once. Your existing settings
and game profiles stay in `~/.config/nv-control`.

From v0.0.2, open **Settings → Updates** to check for new releases. On startup,
packaged builds check GitHub and show an update in the sidebar when one is
available. You can turn this check off. Downloads and installation require
your approval. The updater verifies the package signature and version, then
offers to restart NV Control. DEB and RPM updates may require administrator
approval. The DLSS library check is a separate setting.

## Using NV Control

- Press **Ctrl+,** for settings, **Ctrl+B** to collapse the sidebar, and
  **Alt+Z** to toggle the overlay. You can change the overlay shortcut.
- Set a global profile or choose a game to override individual settings.
  Launch-time DLSS changes take effect the next time you start a supported game.
- Use **Launch options** in a game's profile to set up the Steam wrapper.
  Exit Steam before letting NV Control edit launch options.
- On Wayland, try borderless or windowed mode if exclusive fullscreen hides
  the overlay.

## Build from source

Install the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux),
Rust via rustup, Node.js and npm. The repository pins the Rust toolchain.

```sh
npm --prefix ui ci
make dev
```

Use `make ui` for a browser preview with sample data, `make test` for Rust and
TypeScript checks, and `make build` for local packages. See the
[architecture](docs/ARCHITECTURE.md), [polkit helper](src-tauri/polkit/README.md)
and [release process](docs/RELEASING.md).
