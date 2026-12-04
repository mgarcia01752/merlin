# Downstream measurement-based channel requests

From the checkout root, import the [single-channel manifest](../../measurements/downstream/single-channel/import.json) and pass the resulting scenario to one of these complete channel requests. Use fresh output filenames. The [experiment guide](../../../docs/user/impairments/experiments.md) shows both commands.

| Request | Use |
| --- | --- |
| [Measured channel](single-channel/channel-measured.json) | Run the measured response and RxMER with the selected profile. |
| [Measured constellation](single-channel/channel-constellation.json) | Inspect bounded transmit and receive I/Q. |
| [Pilot estimation](single-channel/channel-pilot-estimated.json) | Inspect the pilot-derived receiver on the measured response. |
| [24 MHz](channel-widths/24mhz/) and [90 MHz](channel-widths/90mhz/) | Run a synthetic channel using the explicit bit loading of one of four profiles. Each folder has one standalone request per profile. |

For example, run `target/debug/ofdm-fec channel --input examples/cli/downstream/channel-widths/24mhz/channel-profile-3.json --output result.json`. The [width measurements](../../measurements/downstream/channel-widths/README.md) contain the associated import manifests, synthetic observations and provenance.
