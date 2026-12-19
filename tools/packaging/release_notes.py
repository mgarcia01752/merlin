#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Render release instruction links from the actual workflow repository/tag."""
import argparse
import re
from pathlib import Path
from asset_names import asset_name
from common import ROOT, checksum_manifest, version

BYTES_PER_MB = 1_000_000


def downloads(release: str) -> dict[str, str]:
    """Identify the six supported downloads for the current release workflow."""
    wheel = f"merlin_ofdm-{release}-cp312-abi3"
    return {
        "DEB": asset_name("desktop", release, "ubuntu24.04", "amd64", "deb"),
        "MSI": asset_name("desktop", release, "windows", "amd64", "msi"),
        "CLI": asset_name("cli", release, "ubuntu24.04", "amd64", "deb"),
        "ARCHIVE": asset_name("cli", release, "linux", "amd64", "tar.gz"),
        "LINUX": f"{wheel}-linux_x86_64.whl",
        "WINDOWS": f"{wheel}-win_amd64.whl",
    }


def verified_sizes(directory: Path, names: dict[str, str]) -> dict[str, int]:
    """Measure only the complete, unmodified output of collect_release."""
    manifest = directory / "SHA256SUMS"
    paths = [directory / name for name in names.values()]
    if directory.is_symlink() or set(directory.iterdir()) != {*paths, manifest}:
        raise ValueError("Missing or unexpected release assets")
    if any(path.is_symlink() or not path.is_file() or not path.stat().st_size for path in [*paths, manifest]):
        raise ValueError("Expected nonempty regular release files")
    if manifest.read_bytes() != checksum_manifest(paths).encode("ascii"):
        raise ValueError("Release checksum mismatch")
    return {key: (directory / name).stat().st_size for key, name in names.items()}


def comparison(wheel: int, desktop: int) -> str:
    """Compare same-platform downloads without assuming the wheel is smaller."""
    if wheel == desktop:
        return "the same size as"
    change = abs(1 - wheel / desktop) * 100
    direction = "smaller" if wheel < desktop else "larger"
    return f"{change:.1f}% {direction} than"


def render(repository: str, tag: str, directory: Path) -> str:
    """Render tagged Markdown from the validated publication directory."""
    release = version()
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository) or tag != f"v{release}":
        raise ValueError("Release links require an actual repository and matching VERSION tag")
    names = downloads(release)
    sizes = verified_sizes(directory, names)
    values = {
        **names, "TAG": tag, "REPOSITORY": repository,
        "FOLDER": names["ARCHIVE"].removesuffix(".tar.gz"),
        "UBUNTU_DIFF": comparison(sizes["LINUX"], sizes["DEB"]),
        "WINDOWS_DIFF": comparison(sizes["WINDOWS"], sizes["MSI"]),
        "SUM_BYTES": str((directory / "SHA256SUMS").stat().st_size),
    }
    for key, size in sizes.items():
        values[f"{key}_MB"] = f"{size / BYTES_PER_MB:.2f} MB"
        values[f"{key}_BYTES"] = f"{size:,}"
    template = (ROOT / "docs/user/install/release-notes.md").read_text(encoding="utf-8")
    for kind, path in re.findall(r"/(blob|tree)/@TAG@/([^ )]+)\)", template):
        target = ROOT / path
        if not (target.is_file() if kind == "blob" else target.is_dir()):
            raise ValueError(f"Missing release reference: {path}")
    return re.sub(r"@([A-Z_]+)@", lambda match: values[match[1]], template)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--assets", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    notes = render(args.repository, args.tag, args.assets)
    with args.output.open("x", encoding="utf-8", newline="\n") as output:
        output.write(notes)
