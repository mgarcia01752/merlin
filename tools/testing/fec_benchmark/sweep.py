# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Schedule an explicit coarse flat-RxMER survey using the resumable native point runner."""
from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

from merlin import common
from merlin.types import BitsPerCell

from native_points import Direction

# Uniform payload constellations exposed by the downstream CMTS builder.
DOWNSTREAM_ORDERS = (16, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384)
# Upstream data loadings cover two through twelve bits per cell.
UPSTREAM_ORDERS = tuple(2 ** bits for bits in range(2, 13))
# Offsets only choose experimental inputs. Thresholds come from actual decoder outcomes.
COARSE_OFFSETS_DB = (*range(-4, 9), 12)


def main() -> int:
    """Visit both spacings at each selected executable order, reusing verified points on restart."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--direction", type=Direction, choices=list(Direction), required=True)
    parser.add_argument("--bits", type=int, required=True)
    parser.add_argument("--seed", nargs="+", type=int, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    orders = DOWNSTREAM_ORDERS if args.direction == Direction.DOWNSTREAM else UPSTREAM_ORDERS
    for order in orders:
        bound = common.minimum_snr_db(BitsPerCell(order.bit_length() - 1))
        if bound is None:
            raise ValueError(f"Missing native Shannon reference for {order}-QAM")
        # The synthetic downstream wire representation stores quarter dB.
        levels = sorted({max(0.0, round(4 * (bound + offset)) / 4) for offset in COARSE_OFFSETS_DB}, reverse=True)
        subprocess.run([sys.executable, str(Path(__file__).with_name("run.py")), "run",
                        "--direction", args.direction, "--order", str(order), "--spacing", "25", "50",
                        "--bits", str(args.bits), "--seed", *map(str, args.seed), "--db", *map(str, levels),
                        "--output", str(args.output)], check=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
