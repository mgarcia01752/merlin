# Reconstructing the runtime

[Investigation](design.md#us-audit-04) · [Original report](../fec-benchmark/design.md#report-display-and-test-system) · [Artifact digests](data/artifacts.csv)

| Property | Historical generation | Controlled replay |
| --- | --- | --- |
| CPU | Intel i7-13700HX, eight virtual CPUs. Original flags unavailable | Intel Core Ultra 9 290HX Plus, VMware, 16 logical CPUs, AVX2 and FMA advertised |
| OS | Linux x86-64 VM. Host 22.04.5 and Ubuntu 24.04 Docker, original kernel unknown | Ubuntu 22.04.5 Linux 6.8.0-163-generic throughout, alternative 24.04.5 and 26.04.1 userspaces |
| Math | Coarse campaign script invokes merlin-local-fec-bench:ubuntu24 with two CPUs. Docker build log records libc6 2.39-0ubuntu8.13. Image not retained here. Exact historical host patch unknown | glibc/libm 2.35-0ubuntu3.20, 2.39-0ubuntu8.8 and 2.43-2ubuntu2.3. Same VM and Python executable |
| Compiler | Rust 1.100.1 release. Historical LLVM, target overrides and LTO flags not independently captured | Rust 1.100.1 20ddd0171, LLVM 23.1.5. Locked Cargo release x86_64-unknown-linux-gnu, default optimization 3, no explicit whole-program LTO or native CPU override |
| Python | CPython 3.12.16, MERLIN 0.8.4 wheel | Same CPython, retained 0.8.4 ABI extension, locked rebuilds and 1.0.5. NumPy 2.2.6 used only offline for analysis |
| FP environment | Unavailable | fegetround 0, MXCSR 0x1fa0 before replay in all three Python processes. FTZ and DAZ clear. Half minimum positive normal survived round trip |

Ubuntu Base tarballs came from the Ubuntu CD image releases directory for each version, verified against SHA256SUMS. The [runtime hashes](data/runtime.csv) include the dynamic loaders, math libraries, manifests, locked packages and engine. Original Docker base digest 168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391. The preserved current-campaign.sh runs both coarse sweeps inside that image. The host execute-g.sh runs shaped cases in the wheel environment. No per-trial platform receipt survives for refinement. The [manifest](../fec-benchmark/data/v1/manifest.json) lists both operating systems.

The same unmodified CPython extension reproduces both sides. This holds compiler, vectorization, link-time choices, CPU model, virtualization, work order, user inputs and optimization constant. A glibc feature mask tests dispatch, not all compiled FMA instructions. There is no evidence for a compiler defect. A native Windows machine, independent bare-metal Linux, different CPU, original VM and original image were unavailable. Cross-platform certification remains pending.

## Random stream

[Residual generation](../../../../crates/ofdma/src/channel/residual.rs) initializes ChaCha8 with the noise seed encoded little-endian in 32 bytes. Every symbol consumes I then Q at every bin, including inactive carriers. The observer clones the entry state, replays consumed u32 words through the measured ending counter and records the counter after each pair. [Independent reconstruction](../../../../tools/testing/upstream_audit/noise.py) uses the locked distribution tables read-only. The low eight bits choose the rectangle. The high 52 bits yield a signed uniform. Extra acceptance draws use 53 bits and tails use open midpoints with log. The density test uses exp. Each reconstructed pair and ending offset is compared exactly, including resets between grants.

[Counts](data/noise.csv) cover 6,488,064 normal samples, 6,626,503 u64 draws, 42,817 rejects including tail retries and 1,640 tail entries per side. Repeated sources are included. All raw words, Gaussian components, active powers, square-root scales and scaled grids match. The applied residual is a windowed inverse transform. Its time samples can differ even when the grid agrees. A shared seed alone would not establish this result.

## Additional compiler controls

The isolated 700-value fixture maintained both outcomes when rebuilding the locked decoder dependency with diagnostic Cargo package overrides for optimization levels 1 and 3. Separately, compiling only the test caller with opt-level=1, target-feature=+fma or no-vectorize-loops reproduced both outcomes. The caller experiment does not change the prebuilt dependency. Neither experiment establishes invariance across other toolchains or vectorized implementations. The exact 2.39-0ubuntu8.13 archive package was unavailable from the tested Ubuntu mirror. Reproduction used the verified Base image listed in the runtime table.
