#!/usr/bin/env python3
"""Stage signed Linux assets and the Tauri update feed for GitHub Releases."""

import argparse
import hashlib
import json
import os
from datetime import datetime, timezone
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CONFIG = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text())
VERSION = CONFIG["version"]
REPO = "https://github.com/Steez-47/linux-nv-app"
RPM_KEY = ROOT / "packaging/nv-control-rpm.asc"


def checksum(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return f"{digest.hexdigest()}  {path.name}\n"


def rpm_signer():
    info = subprocess.check_output(
        ["gpg", "--batch", "--with-colons", "--show-keys", RPM_KEY], text=True
    )
    return next(line.split(":")[9] for line in info.splitlines() if line.startswith("fpr:"))


def prepare(bundle, dest, notes, key):
    signer = rpm_signer()
    shutil.copy2(RPM_KEY, dest / RPM_KEY.name)
    packages = {
        "appimage": f"nv-control_{VERSION}_amd64.AppImage",
        "deb": f"nv-control_{VERSION}_amd64.deb",
        "rpm": f"nv-control-{VERSION}-1.x86_64.rpm",
    }
    platforms = {}
    for kind, name in packages.items():
        # GitHub normalizes spaces in filenames. Sign the final portable name.
        suffix = name.removeprefix("nv-control")
        path = bundle / kind / (CONFIG["productName"] + suffix)
        target = dest / name
        shutil.copy2(path, target)
        if kind == "rpm":
            # RPM 6 requires a native signature. It changes the bytes signed by Tauri.
            subprocess.run(
                ["rpmsign", "--define", f"_openpgp_sign_id {signer}", "--addsign", target],
                check=True,
            )
            with tempfile.TemporaryDirectory() as db:
                subprocess.run(["rpmkeys", "--dbpath", db, "--import", RPM_KEY], check=True)
                subprocess.run(["rpmkeys", "--dbpath", db, "--checksig", target], check=True)
        subprocess.run(
            [ROOT / "ui/node_modules/.bin/tauri", "signer", "sign",
             "--private-key-path", key, "--app-version", VERSION, target],
            cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
            env={"TAURI_SIGNING_PRIVATE_KEY_PASSWORD": "", **os.environ},
        )
        platforms[f"linux-x86_64-{kind}"] = {
            "url": f"{REPO}/releases/download/v{VERSION}/{name}",
            "signature": (dest / f"{name}.sig").read_text().strip(),
        }

    manifest = {
        "version": VERSION,
        "notes": notes,
        "pub_date": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "platforms": platforms,
    }
    (dest / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    subprocess.run(
        ["cargo", "run", "--locked", "--manifest-path", "src-tauri/Cargo.toml",
         "--example", "verify_release", "--", dest],
        cwd=ROOT, check=True,
    )
    checksums = "".join(checksum(path) for path in sorted(dest.iterdir()))
    (dest / "SHA256SUMS").write_text(checksums)
    subprocess.run(
        ["gpg", "--batch", "--local-user", signer, "--armor", "--detach-sign", dest / "SHA256SUMS"],
        check=True,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bundle", type=Path, default=ROOT / "src-tauri/target/release/bundle")
    parser.add_argument("--output", type=Path, default=ROOT / "target/releases" / f"v{VERSION}")
    parser.add_argument("--notes", required=True, help="Short plain-text notes shown in the app.")
    args = parser.parse_args()
    if json.loads((ROOT / "ui/package.json").read_text())["version"] != VERSION:
        parser.error("UI and Tauri versions differ")
    if args.output.exists():
        parser.error(f"Release directory already exists: {args.output}")
    key = Path(os.getenv("TAURI_SIGNING_PRIVATE_KEY_PATH", "~/.tauri/nv-control.key")).expanduser()
    if not key.is_file():
        parser.error("Set TAURI_SIGNING_PRIVATE_KEY_PATH to the existing release signing key")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.output.parent.resolve()) as tmp:
        prepare(args.bundle, Path(tmp), args.notes, key.resolve())
        Path(tmp).rename(args.output)
    print(f"Release assets ready in {args.output}")


if __name__ == "__main__":
    main()
