# MERLIN workbench examples

Use File → Open and choose a `.merlin.json` file. Opening selects the
project's direction and loads its settings; press Start to run. Examples are
self-contained and require no device, network or Python process.

| Direction | Bundles |
| --- | --- |
| [Downstream](downstream/README.md) | Single/multiple RxMER captures, channel 193 collection and 192 MHz notch comparison. |
| [Upstream](upstream/README.md) | 25/50 kHz ideal and synthetic measured-RxMER projects, plus a 50 kHz mixed-IUC Basic starter. |

For a 1,500-byte run open the [downstream](downstream/single/payload-1500-bytes.merlin.json) or [upstream](upstream/ideal-50khz/payload-1500-bytes.merlin.json) payload workbench. Each uses the same accepted scientific inputs as its bundle’s primary project.

The manifest lists nine primary projects, twelve downstream notch companions, two 1,500-byte payload companions and twelve [full-width upstream projects](upstream/full-width-iuc-performance/README.md) (two selectable masters and ten individual fixtures), and two independent [measured Pre-Eq playback projects](upstream/README.md), for 37 direction-specific saved workbenches, plus one paired project in combined_projects. Its `companions` entries list each additional
`.merlin.json` file. [Workbench manifest](manifest.json)

Each bundle includes provenance and applicable LICENSE/NOTICE files. Original downstream
files moved beneath `downstream/` without changing their saved input/capture
bytes. Historical validation commands may name their former locations.

The reserved downstream `multi-rxmer-dschan` folder remains deferred and is not
a runnable project. Source checkouts and standalone CLI packages keep CLI requests in `examples/cli/`.

For a complete upstream scenario with UCD, RxMER and Pre-Eq inputs, start with
[synthetic-rxmer-25khz](upstream/synthetic-rxmer-25khz/README.md) or its
[50 kHz counterpart](upstream/synthetic-rxmer-50khz/README.md). Open the saved
workbench, press Start, then inspect PRBS-RX for actual source and FEC results.
Ideal upstream examples intentionally use no RxMER target. Their RxMER indicator
says **Not used**; PRBS-RX says **Awaiting results** until execution. Neither
state is a missing-configuration warning or a claim that verification passed.

The [combined downstream/upstream example](combined/README.md) opens both tabs from one file. Its original direction fixtures are also available individually.
