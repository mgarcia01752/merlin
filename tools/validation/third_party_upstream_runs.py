# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Run independent third-party clients against the upstream engineering fixtures."""
from __future__ import annotations
from collections.abc import Sequence, Mapping
import argparse
import itertools
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EXAMPLES = ROOT / "examples"
COLLECTION = "full-width-iuc-performance"
SPACINGS = (25, 50)
PROFILES = range(9, 14)
MAX_WORKERS = 8


def arguments(spacing: int, iuc: int, mode: str) -> list[str | Path]:
    """Select either an untouched saved project or the standalone Basic and measurement inputs."""
    raster = f"{spacing}khz"
    if mode == "saved":
        name = "master" if iuc == 9 else f"iuc-{iuc:02}"
        return [mode, EXAMPLES / "workbench/upstream" / COLLECTION / raster / f"{name}.merlin.json"]
    return [mode, EXAMPLES / "api/upstream-full-width" / raster / "basic.json",
            EXAMPLES / "measurements/upstream/rxmer" / COLLECTION / raster, str(iuc)]


def run_case(case: tuple[int, int, str, str], commands: Mapping[str, Sequence[str | Path]], directory: Path) -> None:
    """Preserve stdout only after the independent process exits successfully."""
    spacing, iuc, language, mode = case
    folder = directory / f"{spacing}-{iuc:02}"
    folder.mkdir(parents=True, exist_ok=True)
    result = folder / f"{language}-{mode}.json"
    partial = result.with_suffix(".partial")
    with partial.open("x") as output, result.with_suffix(".log").open("x") as log:
        command = [*commands[language], *arguments(spacing, iuc, mode)]
        print(*command, file=log, flush=True)
        subprocess.run(command, stdout=output, stderr=log, cwd=folder, check=True)
    if result.exists():
        raise FileExistsError(result)
    partial.rename(result)
    print(f"Completed {spacing} kHz IUC {iuc} {language} {mode}", flush=True)


def main() -> None:
    """Execute the configured third-party upstream cases and retain their results."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--rust", required=True, type=Path, help="Standalone release executable")
    parser.add_argument("--python", required=True, type=Path, help="Fresh native-wheel venv interpreter")
    parser.add_argument("--workers", type=int, choices=range(1, MAX_WORKERS + 1), default=2)
    parser.add_argument("--case", action="append", help="Limit to a spacing-iuc-language-mode case")
    args = parser.parse_args()
    # Preserve the venv executable path. Resolving its symlink would run the system interpreter.
    commands = {"rust": [args.rust.resolve()],
                "python": [args.python.absolute(), "-I", EXAMPLES / "api/python/run_third_party_upstream.py"]}
    cases = list(itertools.product(SPACINGS, PROFILES, commands, ("saved", "programmatic")))
    if args.case:
        names = {f"{s}-{i:02}-{lang}-{mode}": (s, i, lang, mode) for s, i, lang, mode in cases}
        unknown = set(args.case).difference(names)
        if unknown:
            parser.error(f"unknown case(s): {sorted(unknown)}")
        cases = [names[name] for name in args.case]
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = [pool.submit(run_case, case, commands, args.output.resolve()) for case in cases]
        for future in futures:
            future.result()


if __name__ == "__main__":
    main()
