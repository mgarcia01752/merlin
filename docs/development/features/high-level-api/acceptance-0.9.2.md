# MERLIN v0.9.2 manual acceptance

Use this worksheet for final development qualification. Keep a separate copy
per host. Record tester, date, OS build, CPU architecture, package filename,
SHA-256, previous version and evidence folder. Use a disposable machine or VM,
a normal user and a recoverable snapshot. Keep personal files out of test logs.
Save a named workbench outside the installation folder and record its hash,
selected IUC and configuration before each upgrade.

Use the [v0.9.2 packages](https://github.com/mgarcia01752/merlin/releases/tag/v0.9.2)
and matching source archive. Verify every download against its release's
SHA256SUMS using [PowerShell](../../../user/install/windows.md#install-and-launch)
or [Ubuntu](../../../user/install/ubuntu-desktop.md). Stop on a mismatch.
Use a separate snapshot with [v0.9.0](https://github.com/mgarcia01752/merlin/releases/tag/v0.9.0)
for upgrades. Never overwrite originals. An automated pass does not close a
manual review. Record actual outcomes even when partial.

## Installation gates

W means Windows 11 x64 with the desktop MSI. U means repeat on Ubuntu 24.04
and 26.04 amd64 with the desktop DEB. Use the default install path unless
the row specifies otherwise. Run the workspace section before removal.

| ARC task and host | Preconditions and action | Expected result and evidence | Actual | Status |
| --- | --- | --- | --- | --- |
| QA-07, UI-MSI-09 · W | Fresh snapshot. Open MSI, inspect wizard, navigate Back and Next, select a different folder, enable the optional desktop shortcut and approve normal UAC. | Legible wizard, correct path, icons and permissions. Record path, wizard and prompt outcome. MSI is unsigned. Keep security controls enabled. | ___ | USER REVIEW REQUIRED |
| UI-MSI-09 · W | Launch from Start, desktop and installed executable. Open a bundled workbench via File → Open. | Normal-user launch, correct icon and version, both direction folders visible. Capture About and picker. | ___ | USER REVIEW REQUIRED |
| UI-WIN-UPDATE-02, WIN-UPDATE-03 · W | From the saved 0.9.0 snapshot check for updates in About. Cancel UAC first. Relaunch and inspect saved state and recovery. Retry and approve. | Cancellation preserves data and reports the outcome. Success opens 0.9.2 with prior settings, shortcuts, install location and saved project intact. Record both paths and install log. | ___ | USER REVIEW REQUIRED |
| UI-MSI-09, QA-07 · W | Restore the 0.9.0 snapshot. Upgrade directly with the 0.9.2 MSI. Reopen saved data. On a disposable copy attempt the older installer. | Version and data verified, downgrade guarded. Record installer messages, file hashes and launch result. | ___ | USER REVIEW REQUIRED |
| UI-WIN-UPDATE-02, WIN-UPDATE-03 · W | On a disposable host with a controlled failed update or reboot-required result, inspect Report Issue, rollback and restart. Do not submit a report. | No false success. Recovery and actionable diagnostics available. Code 3010 reports restart required. Retain redacted last-install.log and before/after versions. Record each unavailable condition separately. | ___ | BLOCKED |
| QA-07, UI-MSI-09 · W | After workspace tests reopen MSI, choose Repair, launch, then uninstall through Installed apps. | Repair restores launch. Removal clears program files and shortcuts while Documents copies survive. Capture results. | ___ | USER REVIEW REQUIRED |
| QA-07 · U | Fresh host. In Downloads run `sudo apt install ./merlin-desktop_0.9.2_ubuntu24.04_amd64.deb`. Launch from the applications menu and open bundled examples offline. | Correct icon, About version, both directions visible and runnable. Capture desktop, picker and APT output. | ___ | USER REVIEW REQUIRED |
| QA-07 · U | On 0.9.0 use About → About MERLIN → Check For Updates. Cancel authentication, inspect recovery, then retry. Repeat direct DEB installation on a restored snapshot. | Cancellation preserves state. Successful upgrade retains workbenches and configuration. Record restart, hashes and package version. Retain APT error and recovery evidence if available. | ___ | USER REVIEW REQUIRED |
| QA-07 · U | After tests run `sudo apt remove merlin`, inspect menu and personal files. | Launcher removed and saved copies preserved. Retain terminal output and hashes. | ___ | USER REVIEW REQUIRED |

## Engineering and consumer reviews

W and U use their installed desktops. Start idle. Open the named directory
under examples/workbench and select workbench.merlin.json unless another
file is named. Use the [tagged examples](../../../../examples/workbench/README.md)
if a source fixture is needed. Record which bundled examples were available.
Use dark and light themes for visual reviews.

| ARC task and host | Action | Expected result and evidence | Actual | Status |
| --- | --- | --- | --- | --- |
| QA-07 · W/U | Run downstream/single. Inspect Receiver → Profile Performance, spectrum and QAM. Save As, close, reopen and repeat. | Record selected profile, compared bits, errors, BER and decoder outcomes. Repeat agrees for identical settings. Capture plot axes and results. | ___ | USER REVIEW REQUIRED |
| WB-US-CONTROLS-01, WB-US-IUC-SELECT-01 · W/U | Open upstream/full-width-iuc-performance/50khz/master.merlin.json. Run default IUC 9. In Simulation Setup select Transmit IUC 13, Apply, Start. Inspect CMTS Receiver → IUC Performance. Save As and reopen. | Separate outcomes for 9 and 13, selection persists. Record receiver MER, bit and word counts and screenshots. | ___ | USER REVIEW REQUIRED |
| WB-US-CONTROLS-01 · W/U | Repeat on the 25khz master. Pause, resume and cancel during execution. Start a fresh run. | Controls follow state, cancellation leaves partial results distinct from completion. Capture progress and final status. | ___ | USER REVIEW REQUIRED |
| US-PREEQ-PLAY-01 · W/U | Run upstream/pre-eq-multipart-ranging. Inspect CM Pre-Eq activations. | Unity at symbol 0, SET at 1 and ADJUST at 2. Record bank and symbol sequence. | ___ | USER REVIEW REQUIRED |
| US-PREEQ-VIEW-01, US-CHANNEL-WB-01 · W/U | Run upstream/pre-eq-packed-snapshots. In Channel Simulator inspect transmit correction C and group delay. Switch banks 1–6, then cancel an unapplied edit. | Bank 2 changes correction, 3–6 retain coefficients with separate identities. Readable axes and gaps. No invented physical response. Original settings survive cancellation. Attach both themes. | ___ | USER REVIEW REQUIRED |
| WB-US-RXMER-EXPORT-01 · W/U | Reopen unchanged 50khz master. Select RxMER → Export PNM Binary. Choose a fresh destination, then test Cancel separately. | Binary matches [original](../../../../examples/measurements/upstream/rxmer/full-width-iuc-performance/50khz/synthetic-cmts-rxmer.bin) by SHA-256. Cancel writes nothing. Retain hashes and viewer image. | ___ | USER REVIEW REQUIRED |
| WB-PNM-DROP-01 · W/U | From Explorer or Files drag the [single example](../../../../examples/workbench/downstream/single) profile, RxMER and estimate binaries individually into idle downstream. Try the upstream binary there, then in upstream. | Compatible files associate in their direction. Wrong direction gives a clear rejection without losing prior inputs. Save and reopen. Capture rejection and restored inputs. | ___ | USER REVIEW REQUIRED |
| API-US-THIRDPARTY-01 · W/U | In a clean CPython 3.12–3.14 x64 environment install the matching wheel offline. From the extracted source run the [Python and external Rust clients](../../../user/api/third-party-upstream.md) for saved and programmatic inputs. Use Rust 1.100.1 for the external client. | No Qt or desktop dependency. Compare matching inputs across languages, including IUC, payload, MER and FEC. Retain commands and JSON. | ___ | USER REVIEW REQUIRED |

## Decision record

Use PASS for demonstrated acceptance, FAIL for a defect, BLOCKED for missing
evidence or environment, PREVIOUSLY ACCEPTED with a linked applicable record,
USER REVIEW REQUIRED for pending sign-off, DEFERRED WITH JUSTIFICATION only
with explicit authorization and reason, or NOT APPLICABLE outside supported scope.
Attach evidence and reviewer/date for every decision. Separate conditions
within a row if outcomes differ.

Installer lifecycle and outstanding user reviews remain gates for v1.0.
[Outstanding ARC dispositions](qualification.md#open-checklist-dispositions-and-release-decision)
separate them from later PHY scope, build optimization and native resource
characterization. [Official checklist](../../checklist.md) entries remain open.
The v0.9.1 installer check stopped publication. Use v0.9.0 as the upgrade source.
