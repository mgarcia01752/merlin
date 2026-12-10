# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Build the downstream Table 3 short-delay representative with the installed native wheel."""
import json

from merlin import downstream
from merlin.channel_design_types import EchoPresetId
from merlin.types import CarrierFrequencyHz, CarrierSpacingHz, PhysicalCarrierIndex


def main() -> None:
    """Preview a realizable short echo and construct executable downstream settings."""
    design = downstream.ChannelEstimateDesign.unity(
        CarrierFrequencyHz(200_000_000), PhysicalCarrierIndex(0), CarrierSpacingHz(50_000), 4096)
    preset = next(row for row in design.presets() if row["id"] == EchoPresetId.SHORT)
    recipe = design.recipe
    recipe["preset"] = preset["id"]
    recipe["echoes"] = preset["echoes"]
    accepted = downstream.ChannelEstimateDesign.from_json(json.dumps(recipe).encode())
    response = accepted.preview()
    print(preset["name"], response["diagnostics"]["taps"], "causal taps")
    print("Maximum complex error:", response["diagnostics"]["maximum_complex_error"])
    print("Executable channel mode:", accepted.build().settings["filter"]["mode"])


if __name__ == "__main__":
    main()
