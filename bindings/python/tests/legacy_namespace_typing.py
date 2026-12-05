# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Check the installed legacy simulation and exception types against the public API."""
from merlin import ApiError, Simulation
from merlin.downstream import Simulation as DownstreamSimulation
from merlin.merlin import ApiError as LegacyApiError, Simulation as LegacySimulation
from merlin.upstream import BasicOfdmaError


def legacy_simulation(simulation: LegacySimulation) -> DownstreamSimulation:
    """Return a legacy simulation through its downstream and root declarations."""
    current: Simulation = simulation
    return current


def public_error(error: BasicOfdmaError) -> ApiError:
    """Preserve the common public exception ancestry through the legacy path."""
    legacy: LegacyApiError = error
    return legacy
