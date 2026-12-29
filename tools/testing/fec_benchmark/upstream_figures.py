# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Draw one paired scientific report from recorded observations only."""

from __future__ import annotations

import csv
from collections import Counter
from importlib import import_module
from pathlib import Path

from plot_theme import Theme

plt = import_module("matplotlib.pyplot")
DATA = Path("docs/development/features/upstream-audit/data")


def read(name: str) -> list[dict[str, str]]:
    """Read measurements with columns named by the report."""
    with (DATA / f"{name}.csv").open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream))


def iterations(histogram: str) -> int:
    """Sum iterations across all words in a single trial."""
    return sum(
        int(i) * int(n) for i, n in (entry.split("=") for entry in histogram.split())
    )


def population(axes: object, rows: list[dict[str, str]], blue: str) -> None:
    """Show all orders using actual run counts."""
    cases = Counter(int(r["order"]) for r in rows)
    total = Counter(int(r["order"]) for r in read("population"))
    orders = sorted(total)
    for axis, values, title in (
        (axes[0, 0], [cases[m] for m in orders], "Differences by QAM order"),
        (
            axes[0, 1],
            [100 * cases[m] / total[m] for m in orders],
            "Affected share within order (%)",
        ),
    ):
        axis.bar(range(len(orders)), values, color=blue)
        axis.set_xticks(range(len(orders)), orders, rotation=45)
        axis.set_title(title)
    levels = Counter(float(r["rxmer_db"]) for r in rows)
    axes[0, 2].bar(list(levels), list(levels.values()), width=0.18, color=blue)
    axes[0, 2].set(
        title="Differences by configured RxMER", xlabel="dB", ylabel="Trials"
    )


def paired(axes: object, rows: list[dict[str, str]], blue: str, orange: str) -> None:
    """Compare matched archive and host outputs."""
    for axis, pair, title in zip(
        axes[1],
        [
            ("archived_bits", "current_bits"),
            ("expected_ber", "observed_ber"),
            ("archived_iterations", "current_iterations"),
        ],
        ["Bit errors", "BER", "Total LDPC iterations"],
    ):
        convert = iterations if title.startswith("Total") else float
        x, y = ([convert(r[key]) for r in rows] for key in pair)
        lo, hi = min(x + y), max(x + y)
        axis.plot([lo, hi], [lo, hi], color=blue, alpha=0.5)
        axis.scatter(x, y, color=orange, alpha=0.72, s=20)
        axis.set(title=title, xlabel="Archived", ylabel="Host")


def numeric_changes(axes: object, rows: list[dict[str, str]], blue: str) -> None:
    """Keep wire error separate from signed near-zero ULPs."""
    ids = {r["index"] for r in rows}
    numeric = [r for r in read("floating") if r["index"] in ids]
    wire = [float(r["max_abs"]) for r in numeric if r["stage"] == "wire"]
    axes[2, 0].hist(wire, bins=10, color=blue)
    axes[2, 0].set(
        title="Peak wire LLR change per trial",
        xlabel="Absolute change",
        ylabel="Trials",
    )
    stages = [
        "roots.im",
        "ifft_output.re",
        "received.im",
        "fft_output.re",
        "equalized.im",
        "distance",
        "wire",
    ]
    ulps = [max(int(r["max_ulp"]) for r in numeric if r["stage"] == s) for s in stages]
    axes[2, 1].barh(stages, ulps, color=blue)
    axes[2, 1].set(title="Peak ULP distance", xscale="log", xlim=(0.5, max(ulps) * 2))


def convergence(
    axes: object, rows: list[dict[str, str]], blue: str, orange: str
) -> None:
    """Compare only the common sampled iteration caps."""
    ids = {r["index"] for r in rows}
    cap = [1, 5, 10, 20, 30, 50]
    decoder = [r for r in read("decoder") if r["index"] in ids]
    for field, label, color in [
        ("decisions_changed", "Different decisions", blue),
        ("convergence", "Different convergence", orange),
    ]:
        counts = [
            sum(
                (
                    int(r[field]) > 0
                    if field != "convergence"
                    else r["archive_converged"] != r["host_converged"]
                )
                for r in decoder
                if int(r["cap"]) == limit
            )
            for limit in cap
        ]
        axes[2, 2].plot(cap, counts, "o-", color=color, label=label)
    axes[2, 2].legend(frameon=False)
    axes[2, 2].set(
        title="Decoder sensitivity", xlabel="Iteration cap", ylabel="Words out of 137"
    )


def attribution(
    axes: object, rows: list[dict[str, str]], blue: str, orange: str
) -> None:
    """Show the first divergence and measured endpoint contributions."""
    for axis, column, title in [
        (axes[3, 0], "stage", "First differing stage"),
        (axes[3, 1], "cause", "Confirmed math effects"),
    ]:
        counts = Counter(r[column] for r in rows)
        bars = axis.bar(list(counts), list(counts.values()), color=[blue, orange])
        axis.bar_label(bars, padding=3)
        axis.set(title=title, ylabel="Trials", ylim=(0, 34))
    sweep = read("low")
    axes[3, 2].bar(
        range(len(sweep)), [int(r["decision_delta"]) for r in sweep], color=orange
    )
    axes[3, 2].set_xticks(range(len(sweep)), [r["order"] for r in sweep], rotation=45)
    axes[3, 2].set(
        title="Lowest coarse level at 50 kHz, seed 41",
        ylabel="Changed mother bits",
        xlabel="QAM order",
    )


def render(theme: Theme, output: Path) -> None:
    """Follow the shared FEC palette and keep both themes on identical axes."""
    rows = read("inventory")
    with plt.rc_context(theme.settings()):
        fig, axes = plt.subplots(4, 3, figsize=(16, 16), constrained_layout=True)
        blue = theme.ink("#2053a1", "#77c7ff")
        orange = theme.ink("#b34418", "#ff9e69")
        fig.suptitle(
            "Upstream OFDMA  /  53 historical differences on Ubuntu 22.04", fontsize=19
        )
        for axis in axes.flat:
            axis.grid(axis="y", alpha=0.22)
            axis.set_axisbelow(True)
            axis.spines[["top", "right"]].set_visible(False)
        population(axes, rows, blue)
        paired(axes, rows, blue, orange)
        numeric_changes(axes, rows, blue)
        convergence(axes, rows, blue, orange)
        attribution(axes, rows, blue, orange)
        fig.savefig(output / f"upstream-{theme.value}.png", dpi=120)
        plt.close(fig)


if __name__ == "__main__":
    for palette in Theme:
        render(palette, DATA.parent)
