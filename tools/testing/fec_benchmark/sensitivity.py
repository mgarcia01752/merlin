# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Inject defects into private copies of known observations, leaving the engines unchanged."""
from __future__ import annotations

from copy import deepcopy
import json

from baseline import BASE
from checkpoints import Counts, verify_counts
from scenarios import PAYLOAD_BITS
from shaped_replay import compare_trial


def reject(label: str, reference: Counts, altered: Counts) -> None:
    """Require a controlled perturbation to fail a normal scientific acceptance check."""
    try:
        verify_counts(altered, PAYLOAD_BITS)
        compare_trial(reference, altered, 1e-8)
    except ValueError as error:
        print(label, "detected", str(error)[:85])
        return
    raise AssertionError(f"Missed scientific defect: {label}")


def main() -> None:
    """Exercise independent denominator checks and agreement of exact selected outcomes."""
    archive = json.loads((BASE / "impairments/cases.json").read_bytes())
    failed = archive["upstream-notch15"]["result"]["counts"]
    good = archive["downstream-flat"]["result"]["counts"]
    for row in (good, failed):
        verify_counts(row, PAYLOAD_BITS)
        compare_trial(row, deepcopy(row), 1e-8)
    reject("Noise power", good, dict(good, observed_mer_db=good["observed_mer_db"] - 3.0103))
    reject("BER denominator", failed, dict(failed, compared_bits=failed["compared_bits"] - 1))
    reject("Word category", good, dict(good, ccw=good["ccw"] - 1, clean_cw=good["clean_cw"] + 1))
    wrong_order = deepcopy(good)
    wrong_order["configuration"]["loading"] = [8]
    reject("Modulation", good, wrong_order)
    reject("Decoder failure", good, dict(good, status="failed"))
    reject("False recovery", failed, dict(failed, bit_errors=0, ber=0.0))


if __name__ == "__main__":
    main()
