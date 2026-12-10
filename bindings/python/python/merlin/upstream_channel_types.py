# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""RF operating envelopes for synthetic upstream channels."""
from typing import Literal, NewType, TypeAlias

#: Upstream split explicitly selected by the operator in a Basic recipe.
OperatingRegion: TypeAlias = Literal["low_split", "mid_split", "high_split"]

#: Planned meaningful payload bits per second of the transmitted baseband waveform.
PayloadBitsPerSecond = NewType("PayloadBitsPerSecond", float)

#: Scheduled coded bit positions per emitted second, including FEC parity and grant pad.
CodedBitsPerSecond = NewType("CodedBitsPerSecond", float)
