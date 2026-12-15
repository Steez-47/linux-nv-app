# Linux releases

NV Control uses Tauri's [updater](https://v2.tauri.app/plugin/updater/).
The app checks the stable GitHub Release's `latest.json` and selects
`linux-x86_64-appimage`, `linux-x86_64-deb` or `linux-x86_64-rpm` based on the
installed package. Each signature covers the package and its version.

## Build

1. Update the version in `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and
   `ui/package.json`. Regenerate both lockfiles and update the download examples.
2. Run `npm --prefix ui ci`, `make test` and `npm --prefix ui run build`.
3. Build with the oldest supported Linux environment so the binaries work with
   its glibc. For v0.0.2, AppImage and DEB were bundled on Ubuntu 22.04 with
   WebKitGTK 4.1 and Ayatana AppIndicator. The RPM was bundled on Fedora with
   libappindicator-gtk3 using the same compiled binaries.

```sh
ui/node_modules/.bin/tauri build --bundles appimage,deb
# On Fedora, with the same release binaries in src-tauri/target/release
PKG_CONFIG_PATH="$PWD/packaging/pkgconfig:$PKG_CONFIG_PATH" \
  ui/node_modules/.bin/tauri bundle --bundles rpm
```

Keep Tauri's per-package binary patching enabled. The updater uses this marker
to select the installation method. Verify native dependencies and test an
install on each distribution. Do release builds without access to signing keys.

## Sign and publish

The release signer needs GnuPG, RPM signing tools, the original Tauri signing
key, and the secret key matching [the RPM public key](../packaging/nv-control-rpm.asc).
Back up both private keys separately. Keep them outside the checkout.
Use the existing keys for subsequent versions so installed copies can
authenticate updates.

Set `GNUPGHOME` to the release keyring. The Tauri key defaults to
`~/.tauri/nv-control.key`. Set `TAURI_SIGNING_PRIVATE_KEY_PATH` to override
the path and supply `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if needed.

```sh
python3 packaging/prepare-release.py --notes "Short release notes for the Updates screen."
```

Use `--bundle` to select another directory containing the three Tauri bundle
folders. The script signs the RPM, signs all three packages with Tauri, verifies
them with the embedded public key, and produces a signed checksum list. It
writes the finished assets to `target/releases/v<VERSION>/`.

Tag the exact source commit and upload **all** files in that directory to the
matching GitHub Release. Keep the generated names intact. Publish the release
as latest only when all assets are present. Verify that an anonymous request to
[the update feed](https://github.com/Steez-47/linux-nv-app/releases/latest/download/latest.json)
returns the new version, the asset hashes match, and a previous build can
update in a disposable location.
