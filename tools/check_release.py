"""Fail when the places that carry the version disagree, or differ from the tag being released."""
import plistlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def cargo_version(manifest: str) -> str:
    return re.search(r'^version = "([^"]+)"', manifest, re.MULTILINE).group(1)


def lock_version(lock: str) -> str:
    return re.search(r'name = "ariadne"\nversion = "([^"]+)"', lock).group(1)


def wrapper_version(script: str) -> str:
    return re.search(r"^version=(\S+)$", script, re.MULTILINE).group(1)


def plist_version(plist: bytes) -> str:
    return plistlib.loads(plist)["version"]


def found(root: Path) -> dict[str, str]:
    return {
        "rust/Cargo.toml": cargo_version((root / "rust/Cargo.toml").read_text()),
        "rust/Cargo.lock": lock_version((root / "rust/Cargo.lock").read_text()),
        "ariadne.alfredui/scripts/ariadne": wrapper_version((root / "ariadne.alfredui/scripts/ariadne").read_text()),
        "info.plist": plist_version((root / "info.plist").read_bytes()),
    }


def problems(versions: dict[str, str], tag: str) -> list[str]:
    wanted = versions["rust/Cargo.toml"]
    apart = [f"{place} says {version}, rust/Cargo.toml says {wanted}" for place, version in versions.items() if version != wanted]
    untagged = [f"the tag is {tag}, the version is {wanted}"] if tag and tag != f"v{wanted}" else []
    return apart + untagged


def main(tag: str) -> int:
    versions = found(ROOT)
    wrong = problems(versions, tag)
    print("\n".join(wrong) if wrong else f"version {versions['rust/Cargo.toml']} everywhere")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else ""))
