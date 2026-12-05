# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Wire values exchanged by the native Qt review drivers."""
from typing import TypeAlias

# JSON scalar, array or object read from the desktop process or its original reference file.
ReviewValue: TypeAlias = str | int | float | bool | None | list["ReviewValue"] | dict[str, "ReviewValue"]
# Named fields emitted for a particular desktop review event.
ReviewRecord: TypeAlias = dict[str, ReviewValue]
