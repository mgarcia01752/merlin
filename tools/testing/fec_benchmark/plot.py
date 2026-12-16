# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Plot the measured receiver sweeps from compact trial inventories using Matplotlib."""
from __future__ import annotations

import argparse
import csv
from collections import defaultdict
from pathlib import Path
from statistics import mean

from importlib import import_module
from typing import Protocol

from plot_theme import DARK_SERIES, Theme
from selection import REGIONS, REGRESSION_BITS, SELECTIONS
from statistics_report import interval

plt = import_module('matplotlib.pyplot')

Trial = dict[str, str]
TITLES = {"downstream": "Downstream profile 0  /  BCH + LDPC",
          "upstream": "Upstream IUC 5  /  scheduled LDPC"}
# Each trial supplies a bounded histogram of actual payload decoder iteration counts.
METRICS = ("Post-FEC BER", "Corrected words (%)", "Uncorrectable words (%)",
           "Mean LDPC iterations", "Observed MER (dB)")


class Panel(Protocol):
    """Matplotlib axes used by a single measured series."""

    def get_xaxis_transform(self) -> object:
        """Return the data-x, axes-y transform."""

    def plot(self, *args: object, **kwargs: object) -> object:
        """Connect empirical markers in order."""

    def scatter(self, *args: object, **kwargs: object) -> object:
        """Mark zero observations below logarithmic axes."""

    def set_yscale(self, value: str) -> None:
        """Set the metric scale."""


def iteration_total(row: Trial) -> int:
    """Recover total iterations from sparse frequency counts."""
    pairs = [entry.split("=") for entry in row["iterations"].split()]
    return sum(int(index) * int(count) for index, count in pairs)


def measurements(rows: list[Trial]) -> tuple[float, ...]:
    """Use actual compared bits and completed decisions as independent denominators."""
    bits = sum(int(row["compared_bits"]) for row in rows)
    words = sum(int(row["total_cw"]) for row in rows)
    measured = [float(row["observed_mer_db"]) for row in rows if row["observed_mer_db"]]
    return (sum(int(row["bit_errors"]) for row in rows) / bits,
            100 * sum(int(row["ccw"]) for row in rows) / words,
            100 * sum(int(row["ufec"]) for row in rows) / words,
            sum(iteration_total(row) for row in rows) / words,
            mean(measured) if measured else float("nan"))


Series = list[tuple[float, tuple[float, ...]]]


def draw_series(axis: Panel, metric: int, points: Series, color: object, order: int) -> None:
    """Show zeros in a separate strip so they never represent a positive error rate."""
    x_values = [db for db, _ in points]
    y_values = [values[metric] for _, values in points]
    if metric == 0:
        zeros = [x for x, y in zip(x_values, y_values) if y == 0]
        axis.scatter(zeros, [-0.035] * len(zeros), transform=axis.get_xaxis_transform(),
                     clip_on=False, marker="|", color=color, s=18)
        y_values = [y if y else float("nan") for y in y_values]
        axis.set_yscale("log")
    label = "QPSK" if order == 4 else f"{order}-QAM"
    axis.plot(x_values, y_values, ".-", color=color, markersize=4, linewidth=1, label=label)


def load_series(source: Path) -> dict[tuple[int, int], Series]:
    """Group independent seeds at each measured level, excluding missing observations."""
    groups = defaultdict(list)
    with source.open(encoding="utf-8") as stream:
        for row in csv.DictReader(stream):
            if int(row["compared_bits"]) and int(row["total_cw"]):
                groups[int(row["spacing_khz"]), int(row["order"]), float(row["rxmer_db"])].append(row)
    output = defaultdict(list)
    for (spacing, order, level), records in sorted(groups.items()):
        output[spacing, order].append((level, measurements(records)))
    return dict(output)


def draw_confidence(axis: object, source: Path, spacing: int, theme: Theme) -> None:
    """Show run-level recovery risk with 95% Wilson intervals for the regression loading."""
    chosen = SELECTIONS[source.stem]
    groups = defaultdict(list)
    with source.open(encoding="utf-8") as stream:
        for row in csv.DictReader(stream):
            if (int(row["order"]) == chosen.order and int(row["spacing_khz"]) == spacing
                    and int(row["requested_bits"]) == REGRESSION_BITS):
                groups[float(row["rxmer_db"])].append(int(row["bit_errors"]) > 0 or
                                                      row["compared_bits"] != row["requested_bits"])
    for level, failures in sorted(groups.items()):
        low, high = interval(sum(failures), len(failures))
        axis.vlines(level, low, high, color=theme.ink("#4787ac", "#55bce8"), linewidth=2)
        axis.plot(level, mean(failures), "o", color=theme.ink("#103452", "#eff9ff"), markersize=4)
    for label, level in zip(REGIONS, chosen[1:]):
        axis.axvline(level, linestyle=":", color=theme.ink("#bf4e20", "#ffac65"), alpha=0.85)
        axis.text(level, 1.06, label, ha="center", fontsize=8, color=theme.ink("#983c16", "#ffca89"))
    axis.set_xlim(min(groups) - 1, max(groups) + 1)
    axis.set_ylim(-0.08, 1.23)
    axis.set_yticks([0, 0.5, 1])
    axis.grid(alpha=0.15)
    axis.set_xlabel("Configured flat RxMER (dB)")


def series_color(theme: Theme, index: int, count: int) -> object:
    """Keep a loading's trace and legend color consistent across the two spacings."""
    if theme is Theme.DARK:
        return DARK_SERIES[index]
    return plt.get_cmap("turbo")((index + 0.5) / count)


def render(source: Path, output: Path, theme: Theme = Theme.LIGHT) -> None:
    """Draw direction-specific panels with zero observations outside the logarithmic scale."""
    series = load_series(source)
    orders = sorted({order for _, order in series})
    levels = [x for points in series.values() for x, _ in points]
    figure, panels = plt.subplots(len(METRICS) + 1, 2, figsize=(14, 18))
    for column, spacing in enumerate((25, 50)):
        panels[0, column].set_title(f"{spacing} kHz carrier spacing", fontweight="bold", pad=12)
        for metric, label in enumerate(METRICS):
            axis = panels[metric, column]
            for index, order in enumerate(orders):
                draw_series(axis, metric, series[spacing, order], series_color(theme, index, len(orders)), order)
            if column == 0:
                axis.set_ylabel(label)
            axis.grid(alpha=0.2)
            axis.set_xlim(min(levels) - 1, max(levels) + 1)
            if metric == 0:
                axis.tick_params(axis="x", pad=13)
        panels[-2, column].set_xlabel("Configured flat RxMER (dB)")
        draw_confidence(panels[-1, column], source, spacing, theme)
    panels[-1, 0].set_ylabel(f"{SELECTIONS[source.stem].order}-QAM recovery failure\n95% Wilson interval")
    figure.suptitle(TITLES[source.stem], fontsize=19, y=0.985, fontweight="bold")
    figure.legend(*panels[0, 0].get_legend_handles_labels(), ncol=6, loc="upper center", bbox_to_anchor=(0.5, 0.962), frameon=False)
    figure.subplots_adjust(top=0.91, bottom=0.065, left=0.085, right=0.975, hspace=0.4, wspace=0.14)
    figure.text(0.5, 0.02, "Ticks below BER mark zero observed errors. BER excludes missed acquisitions. Lower panels use 14,232-bit trials. "
                "Lines join measured points only.", ha="center", fontsize=10)
    figure.savefig(output, dpi=130)
    plt.close(figure)


def main() -> None:
    """Regenerate figures independently of simulation using an explicit CSV and output path."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--theme", choices=[item.value for item in Theme], default=Theme.LIGHT.value)
    args = parser.parse_args()
    theme = Theme(args.theme)
    if args.output.exists():
        parser.error("Choose a new plot destination")
    with plt.rc_context(theme.settings()):
        render(args.source, args.output, theme)


if __name__ == "__main__":
    main()
