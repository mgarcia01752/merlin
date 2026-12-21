# MERLIN — DOCSIS OFDM/OFDMA Simulation Toolkit

**MERLIN @TAG@** includes the [RAVEN PNM 1.0.0 Rust library](https://github.com/@REPOSITORY@/blob/@TAG@/third-party/raven/pnm/README.md). You can build MERLIN from its source archive without a RAVEN checkout. Existing Rust and Python entry points, saved workbenches and the 2,852-trial scientific baseline are preserved.

For downstream JSON imports, declare the actual `pnm-decode` version. Version 1.0.0 establishes the first supported producer baseline. Re-export pre-release captures with RAVEN PNM 1.0.0. See the [import guide](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/impairments/pnm-import.md) and [Rustdoc and Sphinx reference build](https://github.com/@REPOSITORY@/blob/@TAG@/docs/reference/api-reference.md).

## Choose Your MERLIN Distribution

Choose one download for your workflow. **Embedding MERLIN in an application?** Download the Python wheel for your OS, or use the [Rust source](#rust-integration).

| Distribution | Use it for | Qt | Download |
| --- | --- | --- | --- |
| [Desktop Application](#desktop-installation) | Interactive simulation and visualization | Bundled | @DEB_MB@ Ubuntu · @MSI_MB@ Windows |
| [Standalone CLI](#standalone-cli-installation) | Scripts, automation and batch jobs | No | @CLI_MB@ DEB · @ARCHIVE_MB@ archive |
| [API-Only / Headless](#api-only--headless-installation) | Integrating the engines into your own process | No | @LINUX_MB@ Ubuntu · @WINDOWS_MB@ Windows |

## Open a demo

The desktop installers include the demos as individual files. Choose **File → Open → combined → ds-us-full-workbench.merlin.json**, select a direction and press **Start**. Use **Save As** to keep your changes.

To save just one demo for @TAG@, right-click its link and choose **Save link as**. Keep the `.merlin.json` extension and open it with **File → Open**.

[Downstream single capture](https://github.com/@REPOSITORY@/raw/@TAG@/examples/workbench/downstream/single/workbench.merlin.json) · [Upstream ideal 25 kHz](https://github.com/@REPOSITORY@/raw/@TAG@/examples/workbench/upstream/ideal-25khz/workbench.merlin.json) · [Combined downstream and upstream](https://github.com/@REPOSITORY@/raw/@TAG@/examples/workbench/combined/ds-us-full-workbench.merlin.json)

## Engineering workflows

Run the independent downstream OFDM and upstream OFDMA engines with measured PNM inputs or synthetic channels. Compare downstream profiles and upstream IUCs separately. Inspect constellation, spectrum, channel response and RxMER in the [workbench examples](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/workbench-examples.md).

MERLIN uses the RAVEN PNM library for binary measurement codecs. MERLIN checks measurement association and runs the PHY. Downstream uses BCH and LDPC, upstream uses LDPC. Compare recovered payload bits against the source independently of decoder status. Report the bit count alongside BER and keep acquisition failures separate.

The [scientific validation guide](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/validation/README.md) links the 2,852 recorded trials, seeds, configuration manifests and replay instructions. These simulations do not establish DOCSIS certification or field performance. See the [Rust and Python examples](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/README.md) for native integration.

## Release Downloads

Download your file and [SHA256SUMS](https://github.com/@REPOSITORY@/releases/download/@TAG@/SHA256SUMS) (@SUM_BYTES@ bytes) into a clean folder. [Verify the checksum](#checksums-and-verification) before installation. Sizes measure download bytes (1 MB = 1,000,000 bytes). Installed storage and memory use vary.

### Ubuntu 24.04 and 26.04 x64

| Installation guide | Download @TAG@ | Bytes |
| --- | --- | ---: |
| [Desktop Application](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/install/ubuntu-desktop.md) | [`@DEB@`](https://github.com/@REPOSITORY@/releases/download/@TAG@/@DEB@) | @DEB_BYTES@ |
| [Standalone CLI · APT](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/install/linux.md) | [`@CLI@`](https://github.com/@REPOSITORY@/releases/download/@TAG@/@CLI@) | @CLI_BYTES@ |
| [Standalone CLI · portable](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/install/linux.md) | [`@ARCHIVE@`](https://github.com/@REPOSITORY@/releases/download/@TAG@/@ARCHIVE@) | @ARCHIVE_BYTES@ |
| [API-Only · CPython 3.12–3.14](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/python/integration.md) | [`@LINUX@`](https://github.com/@REPOSITORY@/releases/download/@TAG@/@LINUX@) | @LINUX_BYTES@ |

### Windows x64

| Installation guide | Download @TAG@ | Bytes |
| --- | --- | ---: |
| [Desktop Application](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/install/windows.md) | [`@MSI@`](https://github.com/@REPOSITORY@/releases/download/@TAG@/@MSI@) | @MSI_BYTES@ |
| [API-Only · CPython 3.12–3.14](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/python/integration.md) | [`@WINDOWS@`](https://github.com/@REPOSITORY@/releases/download/@TAG@/@WINDOWS@) | @WINDOWS_BYTES@ |

## API-Only / Headless Installation

The Python wheel is **@UBUNTU_DIFF@ the Ubuntu desktop DEB** and **@WINDOWS_DIFF@ the Windows MSI**. It runs MERLIN's native Rust engines inside your Python process. You need no desktop application, Qt, QML, standalone CLI or separate service.

Use MERLIN in PMA, PNM, scientific and engineering applications to evaluate downstream OFDM modulation profiles or upstream OFDMA IUCs. Load PNM measurements, generate synthetic RxMER, model channel impairments or run saved workbenches. Inspect BER and FEC statistics for downstream BCH and LDPC processing and upstream LDPC processing.

### Python integration

Install `merlin-ofdm` and import `merlin`. One stable ABI wheel per OS supports standard GIL-enabled x64 CPython 3.12, 3.13 and 3.14. CI installs the wheel and runs Python examples on Windows and Ubuntu. Run the commands for your platform from the verified download folder.

**Ubuntu** with Python 3 venv support

```bash
python3 -m venv .venv
.venv/bin/python -m pip install --no-index --only-binary=:all: ./@LINUX@
.venv/bin/python -c "import merlin, merlin.downstream, merlin.upstream, merlin.common; print(merlin.__version__)"
```

**Windows** with PowerShell and a supported Python on PATH

```powershell
python -m venv .venv
.\.venv\Scripts\python.exe -m pip install --no-index --only-binary=:all: .\@WINDOWS@
.\.venv\Scripts\python.exe -c "import merlin, merlin.downstream, merlin.upstream, merlin.common; print(merlin.__version__)"
```

[Python Integration Guide](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/python/integration.md) · [Python API Guide](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/python/README.md) · [Wheel compatibility and verification](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/python/releases.md)

### Rust integration

Use the [MERLIN crate](https://github.com/@REPOSITORY@/tree/@TAG@/crates/merlin) from the @TAG@ source tree as a Cargo path dependency. The [standalone consumer manifest](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/third-party-upstream-rust/Cargo.toml) shows how to enable `native-input`. Adjust the relative path for your project. Rust programs call `merlin::downstream` and `merlin::upstream` directly, without the Python wheel.

### Python API Examples

Keep the matching [example tree](https://github.com/@REPOSITORY@/blob/@TAG@/examples/README.md) and [fixture paths](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/README.md) together. Download the @TAG@ source for the scripts, PNM binaries and JSON configurations. The wheel alone does not supply the full examples and captures.

| Python example | Purpose |
| --- | --- |
| [run_single_capture.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/run_single_capture.py) | Simulate one downstream capture |
| [run_single_capture_cm_chan_est.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/run_single_capture_cm_chan_est.py) | Apply a measured channel estimate |
| [run_all_profiles.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/run_all_profiles.py) | Compare downstream modulation profiles |
| [run_designed_rxmer.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/run_designed_rxmer.py) | Design synthetic RxMER impairments |
| [run_upstream.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/run_upstream.py) | Run an upstream OFDMA simulation |
| [run_third_party_upstream.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/run_third_party_upstream.py) | Integrate an external application and inspect IUC performance |
| [generate_upstream_rxmer.py](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/python/generate_upstream_rxmer.py) | Generate synthetic CMTS RxMER |

[All Python Examples](https://github.com/@REPOSITORY@/tree/@TAG@/examples/api/python)

### Rust examples

[Single capture](https://github.com/@REPOSITORY@/blob/@TAG@/examples/api/rust/run_single_capture.rs) · [All Rust examples](https://github.com/@REPOSITORY@/tree/@TAG@/examples/api/rust) · [Standalone Rust consumer](https://github.com/@REPOSITORY@/tree/@TAG@/examples/api/third-party-upstream-rust) · [Third-party upstream integration](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/api/third-party-upstream.md) · [Rust API reference](https://github.com/@REPOSITORY@/blob/@TAG@/docs/reference/public-api.md)

## Desktop Installation

**Ubuntu** — From the verified download folder, keep the local path prefix for APT.

```bash
sudo apt install ./@DEB@
```

**Windows** — Close MERLIN, run the verified `@MSI@` and launch MERLIN from Start. The desktop shortcut is optional. The MSI is unsigned.

## Standalone CLI Installation

On Ubuntu, choose one method. Install the DEB system-wide with APT, or extract the portable archive into a user-owned directory.

```bash
sudo apt install ./@CLI@
ofdm-fec --version
```

```bash
tar -xzf @ARCHIVE@
./@FOLDER@/bin/ofdm-fec --version
```

## Checksums and Verification

**Ubuntu** — Run this in the download folder and confirm that the exact filename you intend to install reports `OK`.

```bash
sha256sum --ignore-missing --check SHA256SUMS
```

**Windows** — In PowerShell, compare the hash of your download with the line for its exact filename in `SHA256SUMS`.

```powershell
Get-ChildItem -File -Path *.whl, *.msi | Get-FileHash -Algorithm SHA256
Get-Content .\SHA256SUMS
```

Stop if the entry is missing or the hash differs. Checksums detect altered downloads but do not authenticate the publisher.

## Documentation and Licensing

[Getting started](https://github.com/@REPOSITORY@/blob/@TAG@/docs/user/getting-started.md) · [Release documentation](https://github.com/@REPOSITORY@/blob/@TAG@/README.md)

MERLIN's Rust simulation libraries, Python bindings and standalone CLI use [Apache-2.0](https://github.com/@REPOSITORY@/blob/@TAG@/LICENSE). The FEC codec also carries the [MIT terms for adapted BCH code](https://github.com/@REPOSITORY@/blob/@TAG@/crates/fec-codec/LICENSE-MIT). The Qt desktop application uses [GPL-3.0-only](https://github.com/@REPOSITORY@/blob/@TAG@/apps/qt/LICENSE). Third-party components retain their respective licenses. See [THIRD_PARTY_NOTICES.md](https://github.com/@REPOSITORY@/blob/@TAG@/THIRD_PARTY_NOTICES.md) and [NOTICE](https://github.com/@REPOSITORY@/blob/@TAG@/NOTICE).

Simulation results do not establish interoperability with physical DOCSIS devices.
