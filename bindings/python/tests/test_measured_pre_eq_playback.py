# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise measured admission and unchanged active state through the installed native API."""
import cmath
import hashlib
import math
import struct
import json
import unittest
from pathlib import Path

import merlin.upstream as upstream

EXAMPLES = Path(__file__).resolve().parents[3] / "examples/workbench/upstream"


class MeasuredPreEqPlayback(unittest.TestCase):
    """Restore and run measured upstream projects with multiple Pre-Eq updates."""
    def test_distributed_inventory_and_consistent_source_aliases(self) -> None:
        """Resolve all shipped Pre-Eq recordings and verify their source aliases."""
        for folder in sorted(EXAMPLES.glob("pre-eq-*")):
            inventory = json.loads((folder / "sha256.json").read_bytes())
            project = folder / "workbench.merlin.json"
            plan = json.loads(json.loads(project.read_bytes())["contents"]["input"]["document"])
            modem = bytes(plan["configuration"]["presets"][0]["assignment"]["cm_mac"])
            headend = bytes(plan["association"]["cmts_mac"])
            self.assertNotEqual(modem, headend)
            self.assertTrue(all(address[0] & 3 == 2 for address in (modem, headend)))
            hashes = {}
            for file in [project, *folder.glob("*.bin")]:
                data = file.read_bytes()
                hashes[file.name] = hashlib.sha256(data).hexdigest()
                if file.suffix == ".bin":
                    self.assertEqual(data[11:23], modem + headend)
            sources = [("ucd", source) for source in plan["ucd_fragments"]]
            if plan["pre_eq_initial"]:
                sources.append(("initial", plan["pre_eq_initial"]))
            sources.extend((event["operation"], event["source"]) for event in plan["pre_eq_events"])
            for kind, source in sources:
                data = bytes(source["bytes"])
                hashes[f"embedded/{kind}-{source['id']}"] = hashlib.sha256(data).hexdigest()
                if kind == "ucd":
                    self.assertEqual(data[6:12], headend)
                elif kind.startswith("ranging_"):
                    for part in json.loads(data)["parts"]:
                        self.assertEqual(bytes(part["message"][:12]), modem + headend)
                else:
                    self.assertEqual(data[11:23], modem + headend)
            self.assertEqual(hashes, inventory)

    def test_measured_run_and_transactional_replacement(self) -> None:
        """Replace a measured plan only after its admission succeeds."""
        for example, banks in (("packed-snapshots", 6), ("multipart-ranging", 3)):
            with self.subTest(example=example):
                file = EXAMPLES / f"pre-eq-{example}/workbench.merlin.json"
                document = json.loads(file.read_bytes())["contents"]["input"]["document"]
                session = upstream.Simulation()
                session.configure_measured_json(document.encode())
                if banks == 6:
                    bad = json.loads(document)
                    bad["pre_eq_events"][0]["source"]["bytes"][16] ^= 1
                    with self.assertRaises(upstream.ApiError) as failure:
                        session.configure_measured_json(json.dumps(bad).encode())
                    self.assertEqual(failure.exception.source_id, 2)
                    self.assertEqual(failure.exception.field, "pre_eq.cm_mac")
                for symbol in range(banks):
                    response = session.configured_response("cm_pre_eq", grant_symbol=symbol,
                                                           first_carrier=74, carrier_count=1)
                    self.assertEqual(response["pre_eq_generation"], symbol + 1)
                delay = session.pre_eq_response(symbol=banks-1, metric="group_delay")
                self.assertEqual(delay["selected"], banks-1)
                self.assertEqual(delay["frequencies_hz"][74], 108_500_000)
                self.assertIsNone(delay["readings"][0])
                self.assertIsInstance(delay["readings"][74], float)
                for symbol in range(banks):
                    for metric in ("magnitude", "group_delay", "phase", "real", "imaginary"):
                        snap = session.pre_eq_response(symbol, "input", metric)
                        self.assertEqual(snap["activations"][symbol]["bank_id"], symbol+1)
                        self.assertEqual(len(snap["readings"]), 2048)
                if banks == 3:
                    unity = session.pre_eq_response(metric="group_delay")["readings"]
                    self.assertEqual(set(value for value in unity if value is not None), {0.0})
                    self.assertEqual(delay["activations"][2]["operation"], "Adjust")
                    # Independent central slope from three consecutive measured s1.14 I/Q pairs.
                    header_bytes = 34
                    first_carrier = 74
                    spacing_hz = 50_000
                    input_bytes = (file.parent / "reported-last-update.bin").read_bytes()
                    samples = [complex(i, q) for i, q in struct.iter_unpack(">hh", input_bytes[header_bytes:])]
                    left = cmath.phase(samples[1] / samples[0])
                    right = cmath.phase(samples[2] / samples[1])
                    expected_ns = -(left + right) * 1e9 / (2 * math.tau * spacing_hz)
                    readings = session.pre_eq_response(2, "input", "group_delay")["readings"]
                    self.assertAlmostEqual(readings[first_carrier + 1], expected_ns, places=8)
                    plan = upstream.MeasuredExperiment.from_json(document.encode())
                    self.assertIsNone(plan.pre_eq_origin(1))
                    for bank, event in enumerate(json.loads(document)["pre_eq_events"], start=2):
                        origin = plan.pre_eq_origin(bank)
                        self.assertEqual(origin["captured_messages"], 6)
                        self.assertEqual(origin["sha256"], hashlib.sha256(bytes(event["source"]["bytes"])).hexdigest())
                with self.assertRaises(upstream.ApiError):
                    session.pre_eq_response(metric="unknown")
                result = json.loads(session.run().to_json())
                self.assertEqual(result["status"], "Completed")
                self.assertEqual(len(result["grants"]), 1)
