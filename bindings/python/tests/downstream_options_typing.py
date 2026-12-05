# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Check native writable request properties and frozen result properties in strict consumers."""
import merlin as m


def configure(options: m.EvaluationOptions, overrides: m.OcdOverrides) -> None:
    """Assign the same public setters available to an ordinary downstream caller."""
    options.receiver_mode = m.ReceiverMode.PILOT_ESTIMATED
    options.limits.runtime = m.RuntimeLimit(1_000)
    options.observation = m.ObservationDuration(100)
    overrides.bandwidth = None


def reject_invalid_write(options: m.EvaluationOptions, capture: m.DPD) -> None:
    """Require precise diagnostics for a wrong setter type and a genuinely read-only capture."""
    options.receiver_mode = "pilot_estimated"  # type: ignore[assignment]
    capture.profile_ids = []  # type: ignore[misc]
