# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Typed projections of the historical project fixtures used by installed-wheel tests."""
from pathlib import Path
import json
from typing import TypedDict


class EmbeddedFile(TypedDict):
    """Original captured bytes and the file identity saved with those bytes."""

    name: str
    byte_length: int
    base64: str
    sha256: str


class ProfileSection(TypedDict):
    """The profile actually selected in the downstream fixture."""

    file: EmbeddedFile
    profile_id: int


class SourceOptions(TypedDict):
    """Finite file/fill settings or continuous generator seed used by a saved source."""

    mode: str
    append: bool
    target_bits: int
    fill_seed: int
    seed: int


class SourceSection(TypedDict):
    """Saved source options and the optional original payload file."""

    options: SourceOptions
    file: EmbeddedFile | None


class MeasurementOptions(TypedDict, total=False):
    """Measurement playback settings under test in historical downstream projects."""

    mode: str
    interval_symbols: str
    selected_captures: list[str]


class MeasurementSection(TypedDict):
    """Original capture collection and association settings used in a parity case."""

    rxmer: list[EmbeddedFile]
    options: MeasurementOptions
    response_tolerance: int


class DownstreamSections(TypedDict):
    """Named sections used by the source, profile and measurement regressions."""

    profile: ProfileSection
    source: SourceSection
    measurements: MeasurementSection


class ReceiverSettings(TypedDict, total=False):
    """Receiver fields read or modified when preparing a saved downstream test project."""

    all_profiles: bool
    selected_profile_ids: list[int]
    noise_seed: int
    duration_ms: int
    receiver_mode: str


class DownstreamFixture(TypedDict):
    """Fields accessed by tests in the native downstream workbench fixture."""

    receiver: ReceiverSettings
    sections: DownstreamSections
    schema_version: int


def single_profile_fixture(path: Path) -> DownstreamFixture:
    """Read an original fixture and exercise only its selected downstream profile."""
    document: DownstreamFixture = json.loads(path.read_bytes())
    document['receiver']['all_profiles'] = False
    return document
