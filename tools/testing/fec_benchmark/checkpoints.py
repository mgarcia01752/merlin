# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Verify scientific result counters and write immutable resumable checkpoints."""
from __future__ import annotations

import hashlib
import json
import math
import os
import tempfile
from pathlib import Path
from typing import NotRequired, TypedDict


class Counts(TypedDict):
    """Compact whole-run native observations, with absent MER or BER represented by null."""
    status: str
    diagnostic: NotRequired[str]
    configuration: NotRequired[dict[str, object]]
    ldpc_failures: NotRequired[int]
    bch_failures: NotRequired[int]
    undetected_words: NotRequired[int]
    recovered_bits: NotRequired[int]
    compared_bits: int
    bit_errors: int
    ber: float | None
    total_cw: int
    clean_cw: int
    ccw: int
    ufec: int
    iterations_histogram: list[int]
    observed_mer_db: float | None
    transmitted_bits: int
    coding_padding_bits: int
    other_overhead_bits: int


def digest(path: Path) -> str:
    """Hash the exact scientific executable, driver or input template."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def canonical(value: object) -> bytes:
    """Encode checkpoint content with stable key order and finite numbers."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def identity(value: object) -> str:
    """Identify a configuration or scientific result independently of filesystem timestamps."""
    return hashlib.sha256(canonical(value)).hexdigest()


def terminal(result: Counts) -> bool:
    """A measured acquisition failure is terminal even when no payload reached the decoder."""
    return result["status"].lower() in {"complete", "completed", "plc_failure", "ncp_failure", "sync_failure"}


def load_checkpoint(path: Path, key: str) -> bool:
    """Resume only a previously completed, intact point with exactly matching inputs."""
    if not path.exists():
        return False
    record = json.loads(path.read_bytes())
    if (identity(record["inputs"]) != key or record["key"] != key
            or record["result_digest"] != identity(record["result"])):
        raise ValueError(f"Checkpoint identity or result mismatch at {path}")
    if not terminal(record["result"]):
        raise ValueError(f"Incomplete run retained at {path}. Use a new output directory to retry.")
    return True


def publish(path: Path, record: object) -> None:
    """Atomically publish a complete record while refusing to replace existing outputs."""
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as stream:
        temporary = Path(stream.name)
        try:
            stream.write(canonical(record))
            stream.flush()
            os.fsync(stream.fileno())
            os.link(temporary, path)
        finally:
            temporary.unlink(missing_ok=True)


def verify_counts(result: Counts, requested_bits: int) -> None:
    """Reject inconsistent decoder and meaningful-source counters before checkpointing."""
    if any(count < 0 for count in (result["clean_cw"], result["ccw"], result["ufec"])):
        raise ValueError("Negative decoder counter")
    if result["total_cw"] != result["clean_cw"] + result["ccw"] + result["ufec"]:
        raise ValueError("Decoder categories do not sum to completed codewords")
    if sum(result["iterations_histogram"]) != result["total_cw"]:
        raise ValueError("Iteration histogram does not cover completed decisions")
    if not 0 <= result["bit_errors"] <= result["compared_bits"] <= result["transmitted_bits"] <= requested_bits:
        raise ValueError("Meaningful-bit counters exceed the source budget")
    if result["compared_bits"] == 0 and result["ber"] is not None:
        raise ValueError("A run without comparisons cannot have a measured BER")
    if result["compared_bits"] and (result["ber"] is None or not math.isclose(
            result["ber"], result["bit_errors"] / result["compared_bits"])):
        raise ValueError("Native BER differs from the independent-comparison denominator")
