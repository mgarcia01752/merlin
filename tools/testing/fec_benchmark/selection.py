# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Frozen, measured flat-input operating points for regression and plot annotations."""
from typing import NamedTuple


class Selection(NamedTuple):
    """One actual loading with descending impairment at the two physical spacings."""
    order: int
    failure_db: float
    correction_db: float
    reliable_db: float


# Native trials with distinct decoder outcomes on both grids, checked at noise seed 41.
REGIONS = ("Failure", "Correction", "Reliable")
SELECTIONS = {"downstream": Selection(256, 22, 24, 36), "upstream": Selection(64, 17, 19, 30)}
REGRESSION_SEED = 41
REGRESSION_BITS = 14_232
