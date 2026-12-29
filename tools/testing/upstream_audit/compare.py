# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Compare exact ordered trace components in the existing plot environment."""

from __future__ import annotations

import argparse
import hashlib
import json
from importlib import import_module
from pathlib import Path

np = import_module("numpy")


def ordered(values: np.ndarray) -> np.ndarray:
    """Monotonic unsigned keys, retaining distinct adjacent signed zeros."""
    words = values.view(np.uint64)
    sign = np.uint64(1 << 63)
    return np.where(words & sign, ~words, words | sign)


def detail(values: np.ndarray) -> dict[str, int]:
    """Characterize zero signs and exceptional values without masking mismatches."""
    return {
        "positive_zero": int(np.sum((values == 0) & ~np.signbit(values))),
        "negative_zero": int(np.sum((values == 0) & np.signbit(values))),
        "subnormal": int(
            np.sum((np.abs(values) < np.finfo(float).tiny) & (values != 0))
        ),
        "nonfinite": int(np.sum(~np.isfinite(values))),
    }


def compare(left: np.ndarray, right: np.ndarray) -> dict[str, object]:
    """Require matching geometry and report exact differences before computing metrics."""
    if left.shape != right.shape or not left.size:
        raise ValueError("Empty or incompatible traces")
    floating = left.dtype.kind == "f"
    x, y = (ordered(left), ordered(right)) if floating else (left, right)
    indices = np.flatnonzero(x != y)
    result = {"n": int(x.size), "unequal": int(indices.size)}
    if indices.size:
        result.update(first=int(indices[0]), last=int(indices[-1]))
    if floating:
        result.update(
            reference=detail(left),
            observed=detail(right),
            sign=int(np.sum(np.signbit(left) != np.signbit(right))),
        )
        if not np.isfinite(left).all() or not np.isfinite(right).all():
            raise ValueError(f"Nonfinite scientific trace: {result}")
        delta = np.abs(left - right)
        result.update(
            max_abs=float(delta.max()),
            mean_abs=float(delta.mean()),
            rms=float(np.sqrt(np.mean(delta**2))),
            from_zero=int(np.sum((left == 0) & (right != 0))),
            max_rel=float(np.max(delta / np.where(left != 0, np.abs(left), np.inf))),
            max_ulp=int(np.max(np.maximum(x, y) - np.minimum(x, y))),
        )
        if indices.size:
            result.update(
                old=hex(int(left[indices[0]].view(np.uint64))),
                new=hex(int(right[indices[0]].view(np.uint64))),
            )
    return result


def analyze(reference: Path, observed: Path) -> None:
    """Compare binary outputs and recompute BER numerator independently."""
    if sorted(p.name for p in reference.iterdir()) != sorted(
        p.name for p in observed.iterdir()
    ):
        raise ValueError("Different stage sets")
    for folder in (reference, observed):
        result = json.loads((folder / "result.json").read_bytes())
        source, payload = (
            (folder / name).read_bytes() for name in ("source", "payload")
        )
        if (
            len(source) != result["compared_bits"]
            or len(source) != len(payload)
            or sum(a != b for a, b in zip(source, payload)) != result["bit_errors"]
        ):
            raise ValueError("Independent payload comparison failed")
    for path in sorted(reference.iterdir()):
        if path.name == "result.json":
            continue
        other = observed / path.name
        kind = "<f8" if path.suffix in (".iq", ".fp") else "u1"
        left, right = (np.fromfile(p, dtype=kind) for p in (path, other))
        parts = (".re", ".im") if path.suffix == ".iq" else ("",)
        for index, suffix in enumerate(parts):
            row = compare(left[index :: len(parts)], right[index :: len(parts)])
            row.update(
                stage=path.stem + suffix,
                reference_sha256=hashlib.sha256(left).hexdigest(),
                observed_sha256=hashlib.sha256(right).hexdigest(),
            )
            print(json.dumps(row, allow_nan=False))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("observed", type=Path)
    args = parser.parse_args()
    analyze(args.reference, args.observed)
