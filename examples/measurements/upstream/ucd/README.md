# Upstream UCD vectors

[minimal.hex](minimal.hex) and [scheduled-50khz.hex](scheduled-50khz.hex) encode authored MAC management envelopes in hexadecimal, starting at the destination address and ending before the CRC. Use the scheduled vector for the 50 kHz configuration. From the source checkout, run `scripts/cargo-local.sh run --locked -p pnm-input --example inspect_ucd` to decode both envelopes to JSON.

[Source revision, license and file hashes](../README.md) · [Upstream input guide](../../../../docs/user/upstream/measurements.md)
