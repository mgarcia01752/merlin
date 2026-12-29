# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Observe ordered US data in an isolated CPU study export only."""

from __future__ import annotations

import argparse
from pathlib import Path

import cpu_build
from cpu_build import replace


def observe(source: Path) -> None:
    """Install local observers in a fresh snapshot, failing on changed anchors."""
    crates = source / "crates"
    phy = crates / "ofdma/src"
    fec = crates / "fec-codec/src"
    dsp = crates / "dsp/src"
    observer = cpu_build.HERE.parent / "upstream_audit/trace.rs"
    for root in (phy, fec, dsp):
        with (root / "lib.rs").open("a", encoding="utf-8") as stream:
            stream.write("\n#[allow(dead_code)] mod trace;\n")
        (root / "trace.rs").write_bytes(observer.read_bytes())
    with (phy / "trace.rs").open("a", encoding="utf-8") as stream:
        stream.write("""
pub fn iq(name: &'static str, values: &[crate::types::Iq]) {
    numbers(name, &values.iter().flat_map(|z| [z.re,z.im]).collect::<Vec<_>>());
}
""")
    insert(
        dsp / "transform.rs",
        "length as f64).sin_cos();",
        'numbers("roots.iq", &[real, imaginary]);',
    )
    transmit(phy, fec)
    channel(phy)
    receive(phy, fec)


def insert(path: Path, anchor: str, call: str) -> None:
    """Attach an observer after a unique statement."""
    replace(path, anchor, anchor + "\ncrate::trace::" + call)


def transmit(phy: Path, fec: Path) -> None:
    """Follow source, coding, mapping, pilots, transform and overlap."""
    framer = phy / "transmitter/framer.rs"
    codec = fec / "upstream_ldpc/codec.rs"
    insert(
        phy / "source/prbs15.rs",
        "self.state = state;",
        'bytes("prbs", &state.to_le_bytes());',
    )
    insert(
        framer,
        "candidate.generate(identity, meaningful)?;",
        'bytes("source", &payload.bits);',
    )
    insert(
        codec,
        "let mut word = self.encoder.encode_bits(information);",
        'bytes("information", information); crate::trace::bytes("mother", &word);',
    )
    insert(
        framer,
        "encode_prefix(&plan, &payload.bits, codecs, limit)?;",
        'bytes("encoded", &encoded);',
    )
    insert(framer, ".apply_bits(&encoded)?;", 'bytes("randomized", &bits);')
    replace(
        framer,
        "self.pilots[cell.carrier] * cell.gain",
        """{
        crate::trace::bytes("pilot_index",&index.to_le_bytes());
        crate::trace::iq("pilot.iq",&[self.pilots[cell.carrier]]);
        self.pilots[cell.carrier] * cell.gain }""",
    )
    replace(
        framer,
        "map_symbol(cell.loading, label)? * cell.gain",
        """
        crate::trace::bytes("label",&label.to_le_bytes());
        let point=map_symbol(cell.loading,label)?;
        crate::trace::iq("point.iq",&[point]); point * cell.gain""",
    )
    insert(framer, "let mut first_useful = Vec::new();", 'iq("grid.iq",&grid);')
    insert(
        framer,
        "let useful = self.transform.inverse(&corrected)?;",
        """
iq("bank.iq",bank.coefficients());
crate::trace::iq("ifft_input.iq",&corrected);
crate::trace::iq("ifft_output.iq",&useful);""".strip(),
    )
    insert(framer, "self.assembler = Some(assembly);", 'iq("transmitted.iq",&output);')


def channel(phy: Path) -> None:
    """Clone RNG only for inspection and recover exactly the consumed integer stream."""
    path = phy / "channel/residual.rs"
    insert(
        path,
        "let power = self.playback.at(self.symbol)?;",
        """bytes("position",
        &self.rng.get_word_pos().to_le_bytes());
        let mut mirror = self.rng.clone();""",
    )
    insert(
        path,
        "let gq: f64 = self.rng.sample(StandardNormal);",
        'numbers("normal.fp",&[gi,gq]); crate::trace::bytes("draw",&self.rng.get_word_pos().to_le_bytes());',
    )
    insert(path, "let scale = (rho * 0.5).sqrt();", 'numbers("scale.fp",&[rho,scale]);')
    replace(
        path,
        "self.ready = self.assembly.push(&self.transform.inverse(&grid)?)?.samples;",
        """
        let mut raw=Vec::new();
        while mirror.get_word_pos() < self.rng.get_word_pos() {
            raw.extend_from_slice(&rand::RngCore::next_u32(&mut mirror).to_le_bytes());
        }
        crate::trace::bytes("raw",&raw);
        crate::trace::iq("noise_grid.iq",&grid);
        let noise=self.transform.inverse(&grid)?;
        crate::trace::iq("noise_ifft.iq",&noise);
        self.ready = self.assembly.push(&noise)?.samples;""",
    )
    insert(
        path,
        "let value = sample + candidate.ready[candidate.cursor];",
        'iq("applied.iq",&[candidate.ready[candidate.cursor]]);',
    )
    insert(path, "candidate.next_tick = end;", 'iq("received.iq",&samples);')


def receive(phy: Path, fec: Path) -> None:
    """Capture distances before destructive minima and the complete decoder boundary."""
    path = phy / "receiver/framing.rs"
    insert(
        path,
        "self.frame.push(transformed);",
        """
iq("fft_input.iq",&self.current);
crate::trace::iq("fft_output.iq",self.frame.last().unwrap().as_ref().unwrap());""".strip(),
    )
    insert(
        path,
        "self.last_corrected.push(value);",
        """
iq("equalized.iq",&[value]);
crate::trace::iq("estimate.iq",&[estimates[cell.carrier].unwrap()]);
crate::trace::bytes("carrier",&cell.carrier.to_le_bytes());""".strip(),
    )
    insert(
        phy / "signal_processing/demapping.rs",
        "let mut width = distances.len();",
        'numbers("distance.fp",&distances);',
    )
    insert(
        path,
        "let soft = self.mask.apply_llrs(&demapper_llrs)?;",
        """
numbers("demapper.fp",&demapper_llrs);
crate::trace::bytes("loading",&[cell.loading as u8]);
crate::trace::numbers("variance.fp",&[self.policy.variance()]);
crate::trace::numbers("unmasked.fp",&soft);""".strip(),
    )
    insert(
        path,
        "let decoded = codecs.get(settings)?.decode(&self.word_llrs)?;",
        """
numbers("wire.fp",&self.word_llrs);
crate::trace::bytes("recovered",&decoded.information_bits);
crate::trace::bytes("decision",&decoded.mother_codeword);
crate::trace::bytes("outcome",&[decoded.iterations as u8,decoded.converged as u8,
    decoded.parity_valid as u8,decoded.shortened_zeros_valid as u8]);""".strip(),
    )
    insert(
        path,
        "let payload_count = word.prefix_bits(self.meaningful_bits);",
        'bytes("payload",&decoded.information_bits[..payload_count]);',
    )
    codec = fec / "upstream_ldpc/codec.rs"
    anchor = "let (converged, output) = match self.decoder.decode("
    replace(
        codec,
        anchor,
        """
        crate::trace::numbers("restored.fp",&restored);
        crate::trace::bytes("initial",&restored.iter().map(|v|u8::from(*v<=0.)).collect::<Vec<_>>());
        """
        + anchor,
    )
    anchor = "let hard_decision_changes = output.codeword[..information_bits]"
    replace(
        codec,
        anchor,
        """
        crate::trace::bytes("syndrome",&(0..self.matrix.num_rows()).map(|row|
            self.matrix.iter_row(row).fold(0,|p,c| p ^ output.codeword[*c])).collect::<Vec<_>>());
        """
        + anchor,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("--revision", default="29427372")
    args = parser.parse_args()
    if not args.name.isidentifier():
        parser.error("Choose a new CPU study identifier")
    cpu_build.instrument = observe
    cpu_build.build(cpu_build.LOCAL / args.name, False, args.revision)
