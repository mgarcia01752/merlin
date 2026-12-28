# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Render CPU measurements from the published CSV schema, without running simulations."""
from __future__ import annotations

import argparse
import csv
from importlib import import_module
from pathlib import Path

from plot_theme import Theme

plt = import_module("matplotlib.pyplot")
Row = dict[str, str]
DS = "downstream"
US = "upstream"
PALETTE = ("#3877ce", "#119b85", "#da8036", "#bf5796", "#7e68c9")


def read(folder: Path, name: str, **criteria: str) -> list[Row]:
    """Select one measured series without interpolating missing rows."""
    with (folder / f"{name}.csv").open(encoding="utf-8") as stream:
        rows = [r for r in csv.DictReader(stream) if all(
            float(r[k]) == float(v) if k == "db" else r[k] == v for k, v in criteria.items())]
    if not rows:
        raise ValueError(f"No measurements in {name} for {criteria}")
    return rows


def values(rows: list[Row], key: str) -> list[float]:
    """Convert a measured numeric column, preserving unavailable observations as gaps."""
    return [float(row[key]) if row[key] else float("nan") for row in rows]


def series(axis: object, x: list[float], rows: list[Row], keys: tuple[str, ...],
           labels: tuple[str, ...]) -> None:
    """Draw matched curves with hollow dashed reference markers."""
    for i, (key, label) in enumerate(zip(keys, labels, strict=True)):
        axis.plot(x, values(rows, key), "o--" if i == 0 else ".-", color=PALETTE[i], label=label,
                  linewidth=1.6, markersize=4, markerfacecolor="none" if i == 0 else PALETTE[i])


def sweep(axes: list[object], folder: Path, side: str) -> None:
    """Show observed outcomes once where the engines agree exactly."""
    rows = read(folder, "coarse", direction=side, khz="50", qam="256" if side == DS else "64")
    x = values(rows, "db")
    for axis in axes:
        axis.set_xlabel("Configured RxMER (dB)")
        axis.invert_xaxis()
    for i, field in [(0, "decode"), (2, "ms")]:
        series(axes[i], x, rows, ("before_" + field, "after_" + field), ("Original", "Optimized"))
    axes[0].set_yscale("log")
    series(axes[1], x, rows, ("mean_iterations",), ("Both builds",))
    series(axes[3], x, rows, ("pre_ber", "ber"), ("Pre-FEC", "Final"))
    axes[3].set_yscale("symlog", linthresh=0.0001)
    series(axes[4], x, rows, ("ccw", "ufec"), ("CCW", "uFEC"))
    series(axes[5], x, rows, ("ldpc_failures",), ("Both builds",))


def corrections(axes: list[object], folder: Path, side: str) -> None:
    """Draw five caps at all sampled transition points, then independent damage and size tests."""
    rows = read(folder, "budgets", direction=side)
    levels = list(dict.fromkeys(row["db"] for row in rows))
    for i, field in enumerate(("after_ms", "converged", "bit_errors")):
        for j, level in enumerate(levels):
            group = [r for r in rows if r["db"] == level]
            axes[i].plot(values(group, "limit"), values(group, field), ".-", label=level + " dB",
                         color=PALETTE[j], alpha=.9)
        axes[i].set_xlabel("Iteration limit")
        axes[i].set_xticks([5, 10, 20, 30, 50])
    if side == DS:
        damage = [row for row in read(folder, "isolated", run="isolated7", original="reference/ops")
                  if row["metric"].startswith("bch_decode_")]
        series(axes[3], [int(r["metric"].split("_")[-1]) for r in damage], damage,
               ("baseline_mean", "candidate_mean"), ("Original", "Optimized"))
        axes[3].set_xlabel("Injected errors (bits)")
    else:
        axes[3].set_axis_off()
        axes[3].text(.5, .5, "10   No BCH stage in upstream OFDMA", ha="center",
                     transform=axes[3].transAxes)
    sizes(axes[4], folder, side)
    workers(axes[5], folder, side, False)


def sizes(axis: object, folder: Path, side: str) -> None:
    """Keep the separate reverse-order experiment visible."""
    for i, engine in enumerate(("base", "family_plain")):
        row, = read(folder, "rates", direction=side, run="ds9" if side == DS else "triad", engine=engine, db="45")
        group = [row, *read(folder, "extended", direction=side, engine=engine)]
        axis.plot([0, 1, 2], [v / 1e6 for v in values(group, "bit_s")], "o--" if not i else "o-",
                  color=PALETTE[i], label=("Original", "Optimized")[i])
        if side == US:
            reverse, = read(folder, "reverse", engine=engine)
            axis.scatter([2], [float(reverse["bit_s"])/1e6], color=PALETTE[i], marker="x", s=65)
    axis.set_xticks([0, 1, 2], ["64 KiB", "1 MiB", "10 MiB"])
    axis.set_xlabel("Meaningful payload" + ("   × reverse order" if side == US else ""))


def workers(axis: object, folder: Path, side: str, memory: bool) -> None:
    """Separate repeated-word experiments from whole-application execution."""
    for i, level in enumerate(("45", "24" if side == DS else "32", "22")):
        rows = read(folder, "workers", direction=side, db=level, batch="256")
        y = ([v/1024 for v in values(rows, "peak_kib")] if memory else
             [256e9/v for v in values(rows, "ns")])
        axis.plot(values(rows, "workers"), y, ".-", label=level + " dB", color=PALETTE[i])
    if memory:
        axis.set_ylim(0, 112)
    if not memory:
        axis.set_yscale("log")
    axis.set_xticks([1, 2, 4, 8, 16])
    axis.set_xlabel("Workers per 256-word batch")


def gains(axis: object, folder: Path, side: str, cumulative: bool) -> None:
    """Show matched FEC stage savings with their paired intervals."""
    runs = ([("pairs6", "buffers", "Pack"), ("pairs7", "packed", "Roots")] if side == DS else
            [("slots4", "reference", "Reuse"), ("pairs5", "slots", "Copy"), ("traces", "syndrome", "Family")])
    for run, engine, label in runs:
        row, = read(folder, "timings", run=run, original="reference" if cumulative else engine, db="45", metric="fec")
        mean = float(row["saved"])
        radius = float(row["high"])-mean
        axis.errorbar([label], [mean], yerr=radius, fmt="o", capsize=6, color=PALETTE[1], markersize=8)
    axis.axhline(0, color="gray", linewidth=.9)
    axis.set_xlabel("64 KiB clean • mean and paired 95% interval")


def breakdown(axes: list[object], folder: Path, side: str) -> None:
    """Normalize disjoint FEC stages against total optimized wall time."""
    workers(axes[0], folder, side, True)
    rows = read(folder, "timings", direction=side, original="base", run="ds9" if side == DS else "triad",
                metric="wall")
    for i, key in enumerate(("baseline_mean", "candidate_mean")):
        axes[1].bar([j + (i-.5)*.36 for j in range(len(rows))], values(rows, key), .36,
                    label=("Original", "Optimized")[i], color=PALETTE[i])
    axes[1].set_xticks(range(len(rows)), [r["db"] + " dB" for r in rows])
    gains(axes[2], folder, side, False)
    gains(axes[3], folder, side, True)
    timings = read(folder, "timings", run="pairs7" if side == DS else "traces", original="reference")
    for axis, stages in zip(axes[4:], [("fec", "residual"), ("init", "encode", "decode", "bch_encode", "bch_decode")]):
        axis.set_ylim(0, 130)
        bottom = [0.] * len(rows)
        for index, stage in enumerate(stages):
            data = {r["db"]: float(r["candidate_mean"]) for r in timings if r["metric"] == stage}
            if not data:
                continue
            total = {r["db"]: float(r["candidate_mean"]) for r in timings if r["metric"] == "wall"}
            heights = [100*data[r["db"]]/total[r["db"]] for r in rows]
            axis.bar([r["db"]+" dB" for r in rows], heights, bottom=bottom, color=PALETTE[index],
                     label=stage.replace("_", " ").upper(), width=.62)
            bottom = [a+b for a, b in zip(bottom, heights)]


TITLES = (
    ("LDPC decode (ms)", "Mean iterations per word", "Simulation (ms)", "Bit error rate",
     "Codewords", "Nonconverged LDPC words"),
    ("Optimized simulation (ms)", "Converged LDPC words", "Residual payload errors (bits)",
     "BCH decode (µs)", "Software throughput (Mbit/s)", "Batch throughput (words/s)"),
    ("Process peak (MiB)", "Simulation (ms)", "Incremental FEC savings (ms)",
     "Cumulative FEC savings (ms)", "Optimized wall time (%)", "Payload stages (% of wall)"))


def render(folder: Path, output: Path, theme: Theme, side: str, host: str) -> None:
    """Publish three six-panel sheets for one direction in a selected theme."""
    config = "DS profile 0 • 256-QAM" if side == DS else "US IUC 5 • 64-QAM"
    cases = ("45 / 24 / 18 dB  •  524288 / 56928 / 28464 bits  •  256 / 256 / 64-QAM" if side == DS else
             "45 / 19 / 24 / 18 dB  •  524288 / 14232 / 14232 / 14232 bits  •  256 / 64 / 256 / 64-QAM")
    subtitles = (f"{config}   •   50 kHz   •   14,232 bits   •   limit 50   •   seed 41",
                 f"{config}   •   50 kHz   •   14,232 bits   •   size and worker tests use 256-QAM",
                 cases)
    with plt.rc_context(theme.settings()):
        for page, draw in enumerate((sweep, corrections, breakdown)):
            fig, grid = plt.subplots(3, 2, figsize=(13, 12))
            axes = list(grid.flat)
            draw(axes, folder, side)
            for i, axis in enumerate(axes):
                if not axis.axison:
                    continue
                axis.set_title(f"{6*page+i+1:02}    {TITLES[page][i]}", loc="left", weight="bold", pad=9)
                axis.set_axisbelow(True)
                axis.grid(alpha=.22)
                axis.spines[["top", "right"]].set_visible(False)
                if axis.get_legend_handles_labels()[0]:
                    axis.legend(frameon=False, fontsize=8, ncol=3 if page == 2 else 2,
                                loc="upper right" if page == 2 and i >= 4 else "best")
            fig.suptitle(side.title() + "   /   " + ("Reception", "Correction and scaling", "Runtime composition")[page],
                         x=.07, ha="left", y=.977, weight="bold", fontsize=19)
            fig.text(.07, .923, subtitles[page], fontsize=11)
            fig.text(.07, .018, host, fontsize=10)
            fig.subplots_adjust(left=.08, right=.965, top=.865, bottom=.08, hspace=.57, wspace=.22)
            fig.savefig(output / f"{side}-{page+1}.png", dpi=125)
            plt.close(fig)


def main() -> None:
    """Write new light and dark galleries without overwriting existing evidence."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--host", required=True)
    args = parser.parse_args()
    for theme in Theme:
        output = args.output / theme.value
        output.mkdir(parents=True)
        for side in (DS, US):
            render(args.folder, output, theme, side, args.host)


if __name__ == "__main__":
    main()
