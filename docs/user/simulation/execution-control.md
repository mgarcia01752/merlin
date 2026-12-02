# Send an exact payload

Open a saved downstream or upstream project. In **Simulation control**, beside **Start**, choose **Payload**. Enter **1500**, choose **bytes**, and select **Preview**. The calculated plan shows **12,000 meaningful source bits**. Select **Apply**, then **Start**. Open **Plan / progress** to see the actual run counters and **PRBS-RX** for the independent recovery result. Each tab has its own execution policy. Save writes the active project; reopening restores the canonical count in bits.

| Setting | Meaning |
| --- | --- |
| Allocation | Run the original downstream duration or upstream scheduled allocation. Existing saved projects use this mode by default. |
| Payload | Run a positive whole amount in bits, bytes, KiB or MiB. One byte is eight bits. KiB and MiB use powers of 1024. A one-bit request is valid. |
| Preview | Calculate the allocation from the accepted PHY configuration. The preview leaves the saved policy and source unchanged. |
| Apply | Validate and accept the policy for this direction. Edit an invalid request before starting. |

Downstream runs each selected profile as a separate experiment. A 1,500-byte setting sends 1,500 bytes **per selected profile**. Each plan uses that profile’s loading and the actual symbol packer. The payload-placement duration excludes receiver acquisition and filter/interleaver drain. An exact file must match the requested count; if PRBS fill is enabled, its existing total meaningful length must agree with the requested count. Upstream preserves the original IUC and minislot geometry and calculates a finite number of synthetic grants. Captured MAP execution retains its existing support limits.

Generated, transmitted, recovered, compared and erroneous bits describe different stages. Compare the actual **compared** count and BER after completion or Stop. Downstream counts fully emitted TX codewords. Upstream counts receiver codeword decisions, including failed decisions. Completed upstream grants include scheduled no-transmission opportunities. These distinctions matter when a run stops early. Coding and transport padding are outside the meaningful payload. In downstream, enable comparison through PRBS-RX if required. Payload size does not change the PRBS seed, channel measurements or modulation profile.

[Downstream 1,500-byte example](../../../examples/workbench/downstream/single/payload-1500-bytes.merlin.json) · [Upstream 1,500-byte example](../../../examples/workbench/upstream/ideal-50khz/payload-1500-bytes.merlin.json)

## How much data can I send?

With the **ideal 50 kHz upstream** project, enter **1000000**, choose **bits**, and select **Apply**, then **Start**. This sends 125,000 bytes in 507 simulator-generated grants. Selecting **bytes** for the same number requests eight times as much data.

| Shipped upstream project | Maximum meaningful bits per run with its saved settings | Equivalent bytes | Grants at the limit |
| --- | ---: | ---: | ---: |
| Ideal 50 kHz | 1,229,072 | 153,634 | 622 |
| Ideal 25 kHz | 1,370,200 | 171,275 | 325 |

Both projects allow 16,777,216 waveform samples. One more meaningful bit at either limit requires a whole additional grant and exceeds that budget. Other configurations have different limits because grant geometry, loading, processing and retained results differ. Downstream has a 16 MiB source ceiling per selected profile. The profile must also fit its symbol-placement and execution budgets.

If **Preview** or **Apply** rejects a request, the workbench opens an error popup. Dismiss it with **OK** or **Esc**, edit the amount or unit, and apply again. The last accepted policy and previous run counters remain available. **Start** waits for the corrected policy to be accepted.

![Upstream workbench after independently comparing one million bits](../../images/workbench/payload-million-upstream-dark.png)

[View the error popup for an oversized request](../../images/workbench/payload-limit-popup-dark.png).

## Run the same policy from Python or Rust

From the repository root, these examples use the shipped projects and MERLIN’s installed native Python API. The downstream example uses the first selected profile. The upstream example uses the grant geometry in the 50 kHz project.

```python
import json
from merlin import downstream, upstream
from merlin.common import Project, payload_policy

policy = payload_policy(1500, "bytes")

ds = Project.from_file("examples/workbench/downstream/single/workbench.merlin.json")
request = ds.downstream_plan().request(0).with_execution_policy(policy)
ds_plan = request.execution_plan()
ds_counts = request.run(downstream.FullLoopControl()).execution_progress()
assert ds_plan["policy"]["requested_bits"] == ds_counts["compared_bits"] == 12000

us = Project.from_file("examples/workbench/upstream/ideal-50khz/workbench.merlin.json")
session = us.upstream_simulation()
us_plan = session.execution_plan(policy)
session.set_execution_policy(policy)
report = json.loads(session.run_with_control(upstream.RunControl()).to_json())
assert us_plan["policy"]["requested_bits"] == report["execution"]["compared_bits"] == 12000
```

Rust uses `merlin::common::ExecutionPolicy::Payload { requested_bits: 12_000 }`. A prepared downstream request accepts `with_execution_policy`, returns its preview through `execution_plan` and reports actual counts through `execution_progress`. For an upstream simulation, pass the policy to `execution_plan` for a preview and `set_execution_policy` to accept it. The native report carries the actual counters under `execution`. [Downstream API tests](../../../crates/ofdm/tests/api_full_loop.rs) · [Upstream API tests](../../../crates/ofdma/tests/execution_policy.rs)
