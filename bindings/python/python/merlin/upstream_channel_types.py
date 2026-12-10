# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""RF operating envelopes for synthetic upstream channels."""
from typing import Literal, TypeAlias

#: Upstream split explicitly selected by the operator in a Basic recipe.
OperatingRegion: TypeAlias = Literal["low_split", "mid_split", "high_split"]
