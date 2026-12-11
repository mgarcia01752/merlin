# Send an exact payload

On either tab, open a Workbench and choose **Simulation Setup** beside **Start**. Choose **Payload**, enter **1500**, select **bytes** and choose **Preview**. Downstream shows the allocation for 12,000 meaningful bits per selected profile. Upstream also lets you select the transmitting IUC. Choose **Apply** to accept the draft or **Cancel** to keep the previous settings. **Plan / Progress** in the footer shows the accepted plan and live counters.

In either direction, select **Start** and open **PRBS-RX** for the independent recovery result. Each tab has its own execution policy. Save writes the attached combined project or the active standalone project. Reopening restores the exact meaningful bit count.

| Setting | Meaning |
| --- | --- |
| Allocation | Run the original downstream duration or upstream scheduled allocation. Existing saved projects use this mode by default. |
| Payload | Run a positive whole amount in bits, bytes, KiB or MiB. One byte is eight bits. KiB and MiB use powers of 1024. A one-bit request is valid. |
| Preview | Calculate the allocation for the proposed payload. Upstream includes the transmitting IUC selected in Setup. Preview preserves the accepted settings. |
| Apply | Accept this direction’s validated policy. Upstream accepts the transmitting IUC in the same operation. |

Upstream **Simulation Setup** checks every available transmitting IUC initially. Clear any you want to skip. In Payload mode choose **Per checked IUC** to repeat the entered amount for each IUC, or **Shared total** to divide it evenly. With IUC 9 and 13 checked, a shared 101-bit request sends 51 bits on IUC 9 and 50 on IUC 13. Start runs them in ascending IUC order. Stop cancels the remaining queue. Open **CMTS Receiver → IUC Performance → Compare IUCs** to inspect their independent results. Save/Open retains an explicitly applied selection.

Downstream runs each selected profile as a separate experiment. A 1,500-byte setting sends 1,500 bytes **per selected profile**. Each plan uses that profile’s loading and the actual symbol packer. The payload-placement duration excludes receiver acquisition and filter/interleaver drain. An exact file must match the requested count; if PRBS fill is enabled, its existing total meaningful length must agree with the requested count. Upstream preserves the original IUC and minislot geometry and calculates a finite number of synthetic grants. Captured MAP execution retains its existing support limits.

Generated, transmitted, recovered, compared and erroneous bits describe different stages. Compare the actual **compared** count and BER after completion or Stop. Downstream counts fully emitted TX codewords. Upstream counts receiver codeword decisions, including failed decisions. Completed upstream grants include scheduled no-transmission opportunities. These distinctions matter when a run stops early. Coding and transport padding are outside the meaningful payload. In downstream, enable comparison through PRBS-RX if required. Payload size does not change the PRBS seed, channel measurements or modulation profile.

[Downstream 1,500-byte example](../../../examples/workbench/downstream/single/payload-1500-bytes.merlin.json) · [Upstream 1,500-byte example](../../../examples/workbench/upstream/ideal-50khz/payload-1500-bytes.merlin.json)

## How much data can I send?

On an upstream workbench with a simulator-generated schedule, choose **Payload**, enter **100**, choose **MiB**, then select **Preview**. On the shipped **ideal 50 kHz** project the popup shows **838,860,800 meaningful bits** and **424,525 synthetic grants**. The [verified 100 MiB run](../../development/features/simulation-control/validation.md#long-finite-upstream-execution) recovered and independently compared the entire payload. Rust calculates the required grants from the loaded project. **Apply** accepts the quantity. **Start** runs the transmitter, channel and receiver until that payload finishes or the run stops.

Larger amounts extend the schedule. The upstream simulator processes one grant at a time using the same PRBS source, verifier and sample timeline. Large jobs keep a bounded prefix for detailed inspection, and the totals include all the grants actually processed. A longer run takes more compute time. Pause, Resume and Stop remain available. Each grant must fit its processing budget, a deliberately reduced total sample budget is honored, and physical positions, counters and timestamps must fit their native representations. Fixed scheduling inputs retain their restrictions. Downstream keeps its existing per-profile source and placement limits.

While the selected direction runs, the footer shows completed symbols downstream or completed grants upstream, with elapsed time underneath. Open **Plan / Progress** for profile, phase and recovered payloads downstream, or emitted samples and compared bits upstream. On the PRBS blocks, TX pulses when meaningful payload bits are transmitted and RX pulses when bits are recovered. The colored side stripes show configuration readiness.

**Plan / progress** opens a separate read-only popup for the active direction. It shows calculated requirements, elapsed time, live counters and the most recent result held by that session. Closing it leaves the simulation and result intact. Reopen it to inspect the counters again. **PRBS-RX / Recovered Data** shows independent verification and BER. **FEC** shows decoder outcomes and retained word detail. A saved workbench preserves the accepted execution policy and inputs. Run it again after reopening to produce fresh results.

[Main workbench after a run](../../images/workbench/upstream-example-completed-dark.png) · [Upstream results popup](../../images/workbench/execution-details-upstream-dark.png) · [Downstream results popup](../../images/workbench/execution-details-downstream-light.png)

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
