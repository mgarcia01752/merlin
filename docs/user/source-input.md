# PRBS-TX

Open **PRBS-TX** in either workbench to inspect the source for that direction.
The shared seed grid shows the PRBS15 seed, bit order and sequence information.
Tab to the seed, enter the new value and choose **Apply** to accept it. **Cancel**
keeps the previous seed. Save the active workbench to keep an accepted change
across sessions. A measured upstream source shows its accepted seed read-only.

![PRBS15 source editor in dark mode](../images/workbench/prbs-tx-dark.png)

Downstream offers **Continuous PRBS15** with a seed from 1 to 32767. Its initial
draft uses 32767 (`0x7fff`). Choose **Apply** to accept it. The polynomial and period
are fixed. The stream continues across codewords; run duration is configured
separately. See the [PRBS15 contract](simulation/prbs.md).

In the downstream editor, choose **File (text / binary)**, then **Open file** to use the Ubuntu desktop's
native GTK chooser. There is no Qt file browser fallback. Canceling the picker
preserves the current draft. The application reports a diagnostic if native
selection is unavailable. File contents remain unchanged in Rust: BOM, line
endings, nulls and invalid UTF-8 are all permitted. The limit is 16 MiB.
Filename, byte/bit counts and original SHA-256 are read-only; select the hash
field to inspect/copy its full value.

![File source and optional fill in dark mode](../images/workbench/prbs-tx-file-dark.png)

**Append PRBS15** is off initially. Without it, the original file is sent once,
followed by idle/filler. Enable it to enter an explicit **Total meaningful bits**
target and independent fill seed (1–32767). The target includes original-file
bits and must be at least that count and at most 134217728. The summary shows
additional PRBS bits. No automatic target is inferred from profile or duration.
Empty files, equal targets and partial-byte fill follow the existing
[file-source rules](simulation/file-source/README.md). Coding padding is separate.
The public Rust source API supplies the byte/bit limits and all displayed file/fill
counts. Editing fill policy shares the immutable original byte buffer rather
than rereading or copying the file. Save/Open retain exact original bytes, name
and hash; generated append and coding padding are not embedded as original data.

```mermaid
flowchart LR
    MODE["PRBS15 seed / exact file with optional fill"] --> DRAFT["Draft options and Rust-owned bytes"]
    DRAFT --> CHECK["Shared Rust source validation"]
    CHECK --> APPLY["Apply: accept source / green PRBS-TX"]
    DRAFT --> CANCEL["Cancel: retain accepted source"]
    APPLY --> JOB["Frozen source / independent verification"]
```

Apply validates and accepts the source for a future run. Cancel/Escape discards
draft changes. Invalid seeds, missing files, failed reads and invalid fill
targets leave accepted source/readiness unchanged. Files are held as immutable
snapshots; later filesystem changes do not alter accepted bytes.

Downstream PRBS-TX turns green after source acceptance. Enable comparison in
PRBS-RX and configure the remaining blocks before starting. Upstream obtains
its source from the accepted upstream configuration and compares automatically.
A completed run may have incomplete file recovery; original-file bits,
appended fill and coding padding have separate accounting in the Rust engine.

See the [workbench](workbench.md) and [architecture](../architecture.md#prbs-tx-source-configuration).
