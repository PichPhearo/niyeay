"""Writes latest.json, which tells installed copies of Niyeay about a new version.

Run it after the setup file was built and signed, see docs/RELEASING.md. It only
needs the Python standard library:

    python scripts/update_info.py

The file is written beside the setup file. Upload both to the release.
"""

from __future__ import annotations

import json
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG = ROOT / "apps/desktop/src-tauri/tauri.conf.json"
SETUP_FILES = ROOT / "target/release/bundle/nsis"
DOWNLOADS = "https://github.com/PichPhearo/niyeay/releases/download"


def update_info(version: str, file_name: str, signature: str) -> dict[str, object]:
    """What the updater of Tauri reads."""
    return {
        "version": version,
        "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": {
            "windows-x86_64": {
                "signature": signature,
                "url": f"{DOWNLOADS}/v{version}/{file_name}",
            }
        },
    }


def main() -> int:
    config = json.loads(CONFIG.read_text(encoding="utf-8"))
    version = config["version"]
    setup = SETUP_FILES / f"{config['productName']}_{version}_x64-setup.exe"
    signature = setup.with_name(f"{setup.name}.sig")
    for file in (setup, signature):
        if not file.exists():
            print(f"{file.name} is missing. Build and sign the setup file first.")
            return 1
    if signature.stat().st_mtime < setup.stat().st_mtime:
        print("The signature is older than the setup file. Build and sign it again.")
        return 1
    text = signature.read_text(encoding="utf-8").strip()
    info = json.dumps(update_info(version, setup.name, text), indent=2)
    output = SETUP_FILES / "latest.json"
    output.write_text(f"{info}\n", encoding="utf-8")
    print(f"{output} is ready for version {version}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
