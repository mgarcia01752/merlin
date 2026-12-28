# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Build an isolated native benchmark engine with fail-closed source probes."""
from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
import time
import tarfile
from pathlib import Path

from checkpoints import digest, publish

ROOT = Path(__file__).resolve().parents[3]
LOCAL = ROOT / "docs/development/local/cpu-fec"
HERE = Path(__file__).parent.resolve()


def replace(path: Path, old: str, new: str) -> None:
    """Require a single exact source anchor in the temporary tree."""
    text = path.read_text()
    if text.count(old) != 1:
        raise ValueError(f"Review changed instrumentation boundary in {path}: {old}")
    path.write_text(text.replace(old, new))


def wrap(path: Path, signature: str, stage: str, observation: str = "") -> None:
    """Time one complete method, retaining the production return type and early exits."""
    text = path.read_text()
    first = text.index("{", text.index(signature)) + 1
    last = text.index("\n" + ("    " if signature.startswith("    ") else "") + "}", first)
    body = text[first:last]
    annotation = ": Result<Vec<u8>, _>" if stage == "encode" else ""
    replace(path, body, f'\nlet measured{annotation} = crate::probe::timed("{stage}", || {{{body}\n}});\n{observation}\nmeasured')


def instrument(source: Path) -> None:
    """Observe only payload operations, excluding NCP, PLC and unrelated matrices."""
    codec = source / "crates/fec-codec/src"
    shutil.copy(HERE.parent / "cpu_fec/probe.rs", codec)
    with (codec / "lib.rs").open("a") as stream:
        stream.write("\npub mod probe;\n")
    for side, name in (("ds", "ldpc.rs"), ("us", "upstream_ldpc/codec.rs")):
        path = codec / name
        wrap(path, "    pub fn new(" + ("settings:" if side == "us" else ")"), "init")
        wrap(path, "    pub fn encode(", "encode",
             'if let Ok(bits)=&measured {crate::probe::sent(bits);}')
        wrap(path, "    pub fn decode(", "decode")
        line = next(line for line in path.read_text().splitlines() if "let matrix = " in line)
        expression = line.split(" = ")[1].rstrip(";")
        replace(path, line, 'let matrix = crate::probe::timed("matrix", || '+expression.rstrip("?")+')'+("?" if expression.endswith("?") else "")+';')
        decoder = ("self.decoder.decode(llrs, max_iterations)" if side == "ds"
                   else "self.decoder.decode(&restored, self.settings.max_iterations)")
        replace(path, decoder, f'crate::probe::timed("toolbox", || {decoder})')
    runner = source / "crates/ofdm/src/simulation/channel/runner.rs"
    after = "*self.summary.execution.recovered_bits.get_or_insert(0) += length;"
    replace(runner, after, after + """
        let ldpc=&word.decoded.ldpc;
        fec_codec::probe::received(&word.ldpc_llrs,length as usize,&ldpc.codeword,
            ldpc.iterations, ldpc.hard_decision_changes, ldpc.success);
        fec_codec::probe::record(format_args!("bch {} {} {}",word.decoded.bch.corrected_bits,
            word.decoded.bch.success,fec_codec::probe::digest(&word.decoded.bch.codeword)));""")
    receiver = source / "crates/ofdma/src/receiver/framing.rs"
    after = "let payload_count = word.prefix_bits(self.meaningful_bits);"
    replace(receiver, after, after + """
        fec_codec::probe::received(&self.word_llrs,payload_count,&decoded.mother_codeword,
            decoded.iterations,decoded.hard_decision_changes,decoded.converged);
        fec_codec::probe::record(format_args!("code {:?} {} {} {}", word.code,word.information_bits,
            decoded.parity_valid,decoded.shortened_zeros_valid));""")
    wrap(codec / "bch.rs", "pub fn encode_bch(", "bch_encode")
    wrap(codec / "bch.rs", "pub fn decode_bch(", "bch_decode")


INPUTS = ("Cargo.toml", "Cargo.lock", "VERSION", "rust-toolchain.toml", "crates",
          "bindings/python", "third-party", "resources", "schemas")


def snapshot(source: Path, revision: str | None) -> str:
    """Use current inputs or an immutable local commit without touching the checkout."""
    commit = subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", (revision or "HEAD") + "^{commit}"],
        text=True).strip()
    if revision:
        with subprocess.Popen(["git", "archive", commit, "--", *INPUTS], stdout=subprocess.PIPE) as proc:
            with tarfile.open(fileobj=proc.stdout, mode="r|") as archive:
                archive.extractall(source, filter="data")
            if proc.wait():
                raise ValueError("Could not export local commit")
        return commit
    paths = subprocess.check_output(["git", "ls-files", "-co", "--exclude-standard", "-z", *INPUTS])
    for relative in paths.decode().split("\0"):
        if relative and Path(relative).is_file():
            destination = source / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(relative, destination)
    return commit


def build(output: Path, plain: bool, revision: str | None) -> None:
    """Compile the locked source snapshot and retain a uniquely named engine."""
    output.mkdir(parents=True, exist_ok=False)
    stage = LOCAL / "build"
    stage.mkdir(parents=True, exist_ok=True)
    # A fresh snapshot avoids stale paths. The target cache is shared only between study builds.
    source = output / "source"
    source.mkdir()
    commit = snapshot(source, revision)
    if not plain:
        instrument(source)
    environment = dict(os.environ, PYO3_PYTHON=sys.executable, CARGO_TARGET_DIR=str(stage))
    command = ["scripts/cargo-local.sh", "build", "--release", "--locked", "--manifest-path",
               str(source / "bindings/python/Cargo.toml")]
    start = time.monotonic()
    subprocess.run(command, env=environment, check=True)
    elapsed = time.monotonic() - start
    shutil.copytree(source / "bindings/python/python/merlin", output / "merlin")
    extension = output / "merlin/_native.so"
    shutil.copyfile(stage / "release/lib_native.so", extension)
    publish(output / "build.json", {"revision": commit,
        "dirty": "" if revision else subprocess.check_output(["git","status","--porcelain"]).decode(),
        "build_seconds": elapsed, "probe": not plain, "command": command, "platform": platform.platform(),
        "affinity": sorted(os.sched_getaffinity(0)), "binary": digest(extension),
        "files": {str(path): digest(path) for path in [HERE / "cpu_build.py", HERE.parent / "cpu_fec/probe.rs",
                  source / "Cargo.lock", source / "bindings/python/Cargo.lock"]}})
    print(json.loads((output / "build.json").read_text()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("--plain", action="store_true")
    parser.add_argument("--revision", help="Snapshot a local Git commit instead of working inputs")
    args = parser.parse_args()
    if not args.name.isidentifier():
        parser.error("Choose a new identifier under the ignored study directory")
    build(LOCAL / args.name, args.plain, args.revision)
