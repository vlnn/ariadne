"""Write the version and the README into info.plist, which Alfred shows on import."""
import plistlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def synced(plist: dict, version: str, readme: str) -> dict:
    return {**plist, "version": version, "readme": readme}


def main(version: str) -> None:
    path = ROOT / "info.plist"
    plist = synced(plistlib.loads(path.read_bytes()), version, (ROOT / "README.md").read_text(encoding="utf-8"))
    path.write_bytes(plistlib.dumps(plist, fmt=plistlib.FMT_XML))


if __name__ == "__main__":
    main(sys.argv[1])
