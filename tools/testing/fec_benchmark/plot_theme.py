# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Shared light and dark presentation for the measured FEC reports."""
from enum import Enum


class Theme(str, Enum):
    """Reader color preference applied only when rendering a published figure."""

    LIGHT = "light"
    DARK = "dark"

    def settings(self) -> dict[str, str]:
        """Use the Workbench dark palette or preserve Matplotlib's published light defaults."""
        if self is Theme.LIGHT:
            return {}
        text = "#e8f0f7"
        ticks = "#c6d6e8"
        return {"figure.facecolor": "#0c1422", "axes.facecolor": "#111e30",
                "axes.edgecolor": "#526980", "axes.labelcolor": text, "text.color": text,
                "xtick.color": ticks, "ytick.color": ticks, "grid.color": "#93a8be"}

    def ink(self, light: str, dark: str) -> str:
        """Pick a contrasting data or annotation color for this background."""
        return dark if self is Theme.DARK else light


# Ordered by loading from violet to coral, avoiding the near-black ends of the light plot map.
DARK_SERIES = ("#b299ff", "#779cff", "#56c2ff", "#51d6bf", "#77e686", "#bde666",
               "#f3de68", "#ffb657", "#ff906b", "#ff7078", "#f88bd4")
