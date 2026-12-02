# Workbench Simulation Control

[Architecture](../../../architecture.md#requested-prbs-payload-length) · [Requirements](../../../requirements.md#req-prbs-length-01) · [Implementation checklist](../../checklist.md#task-prbs-length-01)

## Contracts and ownership

| Owner | Input and responsibility |
| --- | --- |
| Common Rust API in `crates/phy-api` | An execution policy of `{"mode":"allocation"}` or `{"mode":"payload","requested_bits":12000}`. Only the latter has a length. Positive integer bits are canonical. Units, including binary KiB and MiB, are entry/display choices. Reject zero, fractions, overflow and unsupported policies. |
| Downstream full-loop request, source and symbol packer in `crates/ofdm` | Count the accepted profile’s varying modulation and actual eligible cell positions. Use the packer’s pilot mask, control reservations and codeword boundaries. Plan each independently executed profile. Keep useful bits, transport fill, FEC and physical-symbol accounting distinct. Exact files retain every byte. Explicit file/fill targets and a user-selected payload length must agree. |
| Upstream simulation, resource grid and grant plan in `crates/ofdma` | Retain the admitted geometry, IUC loading, pilot families, coding and timing. Select enough synthetic repetitions under execution limits. An actual MAP or other unsupported schedule retains its existing admission error. Measured UCD or RxMER alone does not identify a captured MAP. |
| Direction-specific runtime controls and reports | Generate one continuous source prefix. Account meaningful generated, transmitted, recovered, compared, erroneous and outstanding bits independently. Padding never enters BER. Record completed physical units. Represent unavailable observations explicitly. |
| Direction project owners in `crates/pnm-input` | Store the policy under runtime options. Omitted policy defaults to allocation. Preserve original scientific documents, attachments and unknown-version rejection. Validate exported and reloaded requests before execution. |
| Qt main shell and native Python bindings | Use the direction-specific facade operations for validation, previews, lifecycle and results. Keep one policy per direction. The main workbench owns editable length and shows planned versus actual quantities. PRBS-TX retains its original source controls. |

The planning result describes the scope of its duration and carries only bounded scalar totals. Air time is distinct from wall time. Throughput uses meaningful bits and the stated modeled time interval. Unavailable metrics stay unavailable. Retention and scratch limits apply to calculated workloads before a run starts. Options are adopted only after admission; an invalid draft must prevent accidental execution of an older accepted amount.

### Continuous execution

The existing DS finite request, finite US batch, result reservations and finite source/project contracts assume a bounded end. Continuous execution requires streaming counters and bounded retention across batches, continuity of PRBS and physical timing, explicit finite-file exhaustion, and cancellable chunk admission. Track that as a separate milestone. A selectable finite mode must never imply continuous operation.

## Scientific references

The [upstream compliance matrix](../simplified-ofdma/compliance.md#compliance-matrix) maps PHYv3.1 I20 §§7.4.3, 7.4.5–7, 7.4.11, 7.4.16 and 8.2 and MULPIv3.1 I25 §§6.4.3–5 to mixed visits, shortening, padding and synthetic schedules. The [source register](../simplified-ofdma/compliance.md#source-register) identifies the applicable PHYv4.0 I07 delegation and the limits of MULPI issue verification. Downstream follows the existing [symbol packer](../../../user/symbol-packing.md), [payload transport](../../../user/payload-transport/README.md) and their referenced independent inputs. OSSI capture semantics remain with the existing measurement adapters. Requested useful length, zero-length rejection and repeated simulator grants are simulator policies. Acceptance is bounded by the PHY modes actually admitted by MERLIN.

## Validation

For each PHY check 0, 1, 7, 8, 12,000 and 8,388,608 meaningful bits, exact capacity, multiple words and symbols/grants and a final partial allocation. Verify valid requests against native emitted and independently compared data. For configurations exceeding a named execution limit check the explicit rejection. Include mixed loading, unavailable or immutable schedules, both upstream spacings, source seed and continuous prefix, finite file/fill agreement, pause/resume and early stop. Compare actual error count and denominator, treating zero comparisons as unavailable BER. Count BCH/LDPC, source fill, backend information fill and final transport padding only in their applicable scope.

Run Rust, installed Python and Qt on matching workbenches. Check direction isolation, new and legacy saved projects, original capture hashes and dedicated payload examples alongside all existing runnable examples. Exercise main-shell entry, invalid input, planned and actual totals, both themes and minimum viewport. Run formatting, applicable Clippy and the Qt public API boundary. Record actual commands/results and deferred suites before checking the associated official tasks.
