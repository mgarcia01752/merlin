# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Render the archived native frequency grids and their measured decoder outcomes."""
from __future__ import annotations

import argparse
import gzip
import hashlib
from importlib import import_module
import json
from pathlib import Path

from plot_theme import Theme

plt = import_module("matplotlib.pyplot")
# Native grid tuples contain frequency, optional Designer value, loading and role.
Grid = list[tuple[int, float | None, int | None, str]]
NAMES = {"flat": "Flat", "tilt-12": "Negative tilt", "tilt+12": "Positive tilt",
         "ripple16": "Ripple", "notch15": "Notch", "random5-41": "Seeded variation",
         "protected": "Robust center", "regions-notch": "Three regions"}
DIRECTIONS = ("downstream", "upstream")
HZ_PER_MHZ = 1_000_000


def read_grid(path: Path, checksum: str) -> Grid:
    """Verify the compressed input before reading original carrier-center coordinates."""
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != checksum:
        raise ValueError(f"Modified Designer input {path}")
    return json.loads(gzip.decompress(data))


def plot_inputs(folder: Path, target: Path, theme: Theme) -> None:
    """Plot Designer values and native gross references without joining resource gaps."""
    archive = json.loads((folder / "cases.json").read_bytes())
    figure, axes = plt.subplots(len(NAMES) + 1, 2, figsize=(14, 19), sharex="col", sharey=True)
    for column, direction in enumerate(DIRECTIONS):
        extra = {"alternate": "Main / Skip"} if not column else {"zero-slot": "Zero-loaded minislot"}
        for index, (name, title) in enumerate({**NAMES, **extra}.items()):
            key = f"{direction}-{name}"
            rows = read_grid(folder / (key + ".json.gz"), archive[key]["grid"])
            if column:
                rows = [row for row in rows if 58 <= row[0] / HZ_PER_MHZ < 82]
            axis = axes[index, column]
            draw_grid(axis, rows, archive[key]["result"]["gross_shannon_db"], theme)
            axis.set_title(title, fontsize=11, loc="left", pad=4)
            if not column:
                axis.set_ylabel("dB")
        axes[-1, column].set_xlabel("Carrier center (MHz)")
    figure.suptitle("Downstream profile 0   /   25 kHz                         Upstream IUC 5   /   50 kHz", fontsize=17)
    figure.legend(*axes[0, 0].get_legend_handles_labels(), loc="upper center", bbox_to_anchor=(0.5, 0.963),
                  ncol=3, frameon=False)
    figure.subplots_adjust(top=0.925, bottom=0.05, left=0.065, right=0.98, hspace=0.39, wspace=0.08)
    figure.savefig(target, dpi=125)
    plt.close(figure)


def draw_grid(axis: object, rows: Grid, gross: dict[str, float], theme: Theme) -> None:
    """Use distinct markers for interleaved loading and preserve unavailable quantities."""
    x = [row[0] / HZ_PER_MHZ for row in rows]
    axis.plot(x, [row[1] for row in rows], color=theme.ink("#135f90", "#51d6bf"), linewidth=0.9, label="Native RxMER target")
    axis.scatter(x, [gross.get(str(row[2])) for row in rows], s=2, color=theme.ink("#da6419", "#f3cb56"), label="Gross Shannon reference")
    axis.scatter([row[0] / HZ_PER_MHZ for row in rows if not row[2]],
                 [12 for row in rows if not row[2]], marker="|", s=25, color=theme.ink("#777777", "#c6d6e8"), label="No payload loading")
    axis.set_ylim(10, 62)
    axis.set_xlim(x[0], x[-1])
    axis.grid(alpha=0.18)


def plot_results(folder: Path, target: Path, theme: Theme) -> None:
    """Show each completed experiment and its observed counts without invented log floors."""
    archive = json.loads((folder / "cases.json").read_bytes())
    figure, axes = plt.subplots(1, 4, figsize=(15, 12))
    for column, direction in enumerate(DIRECTIONS):
        values = {k.removeprefix(direction + "-"): r["result"]["counts"] for k, r in archive.items()
                  if k.startswith(direction + "-")}
        for offset, field in enumerate(("bit_errors", "ufec")):
            axis = axes[2 * column + offset]
            counts = [record[field] for record in values.values()]
            axis.barh([label.replace("_compensated", " C").replace("_reference", " R").replace("echo", "E ").replace("_", " / ") for label in values],
                      counts, color=(theme.ink("#226e9e", "#55bce8"), theme.ink("#bd5520", "#ffac65"))[offset], height=0.52)
            axis.invert_yaxis()
            axis.set_xscale("symlog", linthresh=1)
            axis.set_xlim(0, max(counts) * (5 if offset else 48))
            for index, total in enumerate(counts):
                axis.annotate(str(total), (total, index), xytext=(4, 0), textcoords="offset points",
                              va="center", fontsize=8)
            axis.set_title(("Bit errors / 56,928", "Failed words")[offset])
            if offset:
                axis.tick_params(labelleft=False)
            axis.grid(axis="x", alpha=0.2)
    figure.suptitle("Downstream profile 0                                     Upstream IUC 5", fontsize=18)
    figure.text(0.5, 0.026, "Raw counts, log scale above one. E = samples / dBc, R = reference, C = compensation. "
                "Word budgets differ by allocation.", ha="center")
    figure.subplots_adjust(top=0.91, bottom=0.08, left=0.12, right=0.985, wspace=0.76)
    figure.savefig(target, dpi=125)
    plt.close(figure)


def main() -> None:
    """Regenerate publication figures exclusively from archived receiver observations."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--theme", choices=[item.value for item in Theme], default=Theme.LIGHT.value)
    args = parser.parse_args()
    theme = Theme(args.theme)
    args.output.mkdir(exist_ok=True, parents=True)
    for name, draw in (("inputs", plot_inputs), ("outcomes", plot_results)):
        path = args.output / (name + ".png")
        if path.exists():
            parser.error(f"Choose a new destination for {path}")
        with plt.rc_context(theme.settings()):
            draw(args.folder, path, theme)


if __name__ == "__main__":
    main()
