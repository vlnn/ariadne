"""Write the version to release into every file that carries it, and print it.

A merge that set a version of its own keeps it; otherwise the patch number goes up by one."""
import re
import subprocess
from pathlib import Path

import check_release

ROOT = Path(__file__).resolve().parent.parent


def patch_up(version: str) -> str:
    major, minor, patch = version.split(".")
    return f"{major}.{minor}.{int(patch) + 1}"


def next_version(current: str, tags: list[str]) -> str:
    return patch_up(current) if f"v{current}" in tags else current


def bumped_cargo(manifest: str, version: str) -> str:
    return re.sub(r'^version = "[^"]+"', f'version = "{version}"', manifest, count=1, flags=re.MULTILINE)


def bumped_lock(lock: str, version: str) -> str:
    return re.sub(r'(name = "ariadne"\nversion = ")[^"]+', rf"\g<1>{version}", lock, count=1)


def bumped_wrapper(script: str, version: str) -> str:
    return re.sub(r"^version=\S+$", f"version={version}", script, count=1, flags=re.MULTILINE)


WRITERS = {"rust/Cargo.toml": bumped_cargo, "rust/Cargo.lock": bumped_lock, "ariadne.alfredui/scripts/ariadne": bumped_wrapper}


def write(root: Path, version: str) -> None:
    for place, bumped in WRITERS.items():
        path = root / place
        path.write_text(bumped(path.read_text(), version))


def released_tags() -> list[str]:
    return subprocess.run(["git", "tag", "--list", "v*"], capture_output=True, text=True, check=True, cwd=ROOT).stdout.split()


def main() -> None:
    current = check_release.cargo_version((ROOT / "rust/Cargo.toml").read_text())
    version = next_version(current, released_tags())
    write(ROOT, version)
    print(version)


if __name__ == "__main__":
    main()
