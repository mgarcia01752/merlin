# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Reconstruct standard normal draws from a captured ChaCha8 stream and locked tables."""

from __future__ import annotations

import argparse
import ast
import math
import struct
from pathlib import Path


def table(source: str, name: str) -> list[float]:
    """Read just the decimal constants from the installed rand_distr 0.5.1."""
    values = ast.literal_eval(
        source.split(f"ZIG_NORM_{name}: [f64; 257] =")[1].split(";")[0].strip()
    )
    if len(values) != 257:
        raise ValueError("Unexpected distribution table")
    return values


class Replay:
    """Independent scalar calculation over consumed 64-bit pairs."""

    def __init__(self, data: bytes, tables: Path) -> None:
        """Start at the first complex bin and retain rejection counts."""
        source = tables.read_text(encoding="utf-8")
        self.x = table(source, "X")
        self.density = table(source, "F")
        self.data = data
        self.cursor = 0
        self.rejected = 0
        self.tails = 0

    def draw(self) -> int:
        """Read the next two consecutive little-endian words."""
        (value,) = struct.unpack_from("<Q", self.data, self.cursor)
        self.cursor += 8
        return value

    def tail(self, negative: bool) -> float:
        """Sample the outer strip using open uniform midpoints."""
        self.tails += 1
        while True:
            x = math.log(((self.draw() >> 12) + 0.5) / 2**52) / self.x[1]
            y = math.log(((self.draw() >> 12) + 0.5) / 2**52)
            if -2 * y >= x * x:
                return x - self.x[1] if negative else self.x[1] - x
            self.rejected += 1

    def normal(self) -> float:
        """Check each rectangle and consume the additional variate only when needed."""
        while True:
            word = self.draw()
            strip = word & 255
            x = ((word >> 12) / 2**51 - 1) * self.x[strip]
            if abs(x) < self.x[strip + 1]:
                return x
            if strip == 0:
                return self.tail(x < 0)
            low = self.density[strip + 1]
            if low + (self.density[strip] - low) * (
                (self.draw() >> 11) / 2**53
            ) < math.exp(-x * x / 2):
                return x
            self.rejected += 1


def verify(folder: Path, tables: Path) -> None:
    """Require identical FP64 samples and consumption offsets at each complex bin."""
    replay = Replay((folder / "raw").read_bytes(), tables)
    positions = (folder / "draw").read_bytes()
    normal = (folder / "normal.fp").read_bytes()
    if len(positions) != len(normal) or len(normal) % 16:
        raise ValueError("Truncated capture")
    base = last = 0
    for offset in range(0, len(normal), 16):
        expected = struct.pack("<dd", replay.normal(), replay.normal())
        position = int.from_bytes(positions[offset : offset + 16], "little")
        if position < last:
            base += last
        last = position
        if expected != normal[offset : offset + 16] or replay.cursor != 4 * (
            position + base
        ):
            raise ValueError(f"Different draw at bin {offset // 16}")
    if replay.cursor != len(replay.data):
        raise ValueError("Unconsumed variates")
    print(
        f"{folder.name},{len(normal) // 8},{replay.cursor // 8},{replay.rejected},{replay.tails}"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tables", type=Path)
    parser.add_argument("folders", nargs="+", type=Path)
    args = parser.parse_args()
    for path in args.folders:
        verify(path, args.tables)
