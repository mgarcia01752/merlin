# IUC Designer visual checkpoints

> **Superseded on December 1, 2026.** The [simplified OFDMA plan](../simplified-ofdma/design.md) replaces this proposal. The following text records the earlier review. Its pending approvals and six designer tasks are retired. The source audit and native baseline captures remain historical evidence.

Source: the user's **MERLIN — UI Visual Review Checkpoint** accompanying the
[Phase 1 request](request.md). It supplements the
[design](design.md) and [REQ-IUC-07](../../../requirements.md#req-iuc-07).

At the end of each IUC UI milestone:

1. Build the current Qt executable when implementation changes; preserve caches.
2. Open real 25/50 kHz example data through the normal native path. Keep scientific
   metadata/results in their Rust owners. Never use hardcoded illustrative
   modulation, frequencies, pilots, counts or capacities for screenshots.
3. Capture the actual rendered Qt/QML application as PNG on a consistent
   **1600×900** desktop at ordinary scale. A process-owned nested X display is
   permitted for a fixed capture surface; do not change the user's desktop or
   global settings. A render from Qt is actual runtime evidence, not a mockup.
4. Save screenshots, logs and receipts inside
   `docs/development/local/ui-review/`. Name outputs by milestone and state,
   for example `iuc-ui-02-profile-overview-25khz.png`. Preserve executable/source
   hashes, resolution, Qt rendering/scale mode and the exact input identity.
5. Inspect each PNG for layout, readable labels, scaling, clipped controls,
   logical/physical coordinate distinction, legends, source identity, validation
   and Apply/Cancel consistency. Fix issues within the same milestone and capture
   again. Do not manufacture expected pixels, recolour status or composite data.
6. Report the implemented milestone, PNG paths, checks, known visual limitations
   and every difference from the reviewed design. Distinguish a baseline image
   from new implementation, and a text wireframe from a rendered interface.
7. **Stop before the next major UI milestone.** Request the user's review and
   explicit approval. Agent inspection/test success is not user approval; time
   passing is not approval. Record review-ready and approved separately. Leave
   the official milestone unchecked until all its acceptance, including review,
   passes. No commit, push or release is implied by a visual checkpoint.

For IUC-UI-01, production implementation is deliberately absent. Capture the
existing numeric editor as a baseline and review the proposed layout in text.
The first PNG showing the new full overview, coloured groups, selected-group
panel, resource-grid preview and validation controls belongs to IUC-UI-02 after
the initial design approval. Proposed later controls remain visibly disabled
until their owning implementation milestone is accepted.
