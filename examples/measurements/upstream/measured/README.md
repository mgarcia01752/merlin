# Upstream capture association and playback

Open [capture-driven-25khz.json](capture-driven-25khz.json) for 25 kHz or [capture-driven.json](capture-driven.json) for 50 kHz. These synthetic measured-experiment documents embed the configuration and original capture bytes used for playback. The sibling hex vectors expose the individual 25 kHz UCD, 40 dB CMTS RxMER, applied unity correction and last-update correction for inspection.

Use the [measured-plan commands](../../../../docs/user/upstream/measurements.md#configure-and-run-a-measured-plan) to run the JSON through MERLIN and inspect the comparison report. Use the [source inventory](../README.md) for the original revision, license and per-file hashes.
