# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Strict installed-wheel consumer fixture, including three deliberately invalid calls."""
from merlin.types import (
    HistoryByteLimit, HistoryRunLimit, IucHistoryEntry, RetainedBytes, RunToken, SessionId,
)
from merlin.upstream import BatchReport, IucPerformanceHistory


def read_history(report: BatchReport, sessions: HistoryRunLimit, budget: HistoryByteLimit) -> IucHistoryEntry:
    """Exercise inference from an actual history key and require diagnostics on reversed identities."""
    history = IucPerformanceHistory(sessions, budget)
    history.add(SessionId(1), RunToken(2), report)
    session, run = history.entries()[0]
    entry = history.entry(session, run)
    comparison = history.compare([(session, run)])
    used: RetainedBytes = history.retained_bytes
    if used and comparison["classification"] == "compatible":
        assert comparison["runs"][0]["performance"]["iuc"] == entry["performance"]["iuc"]
    # Under --strict, an unused ignore fails if the expected diagnostic disappears.
    history.remove(run, session)  # type: ignore[arg-type]
    history.compare([(run, session)])  # type: ignore[list-item]
    _ = comparison["classificaton"]  # type: ignore[typeddict-item]
    history.remove(session, run)
    history.clear()
    return entry
