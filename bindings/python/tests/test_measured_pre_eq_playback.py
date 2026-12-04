# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise measured admission and unchanged active state through the installed native API."""
import hashlib
import json
import unittest
from pathlib import Path

import merlin.upstream as upstream

EXAMPLES = Path(__file__).resolve().parents[3] / "examples/workbench/upstream"


class MeasuredPreEqPlayback(unittest.TestCase):
    def test_distributed_inventory_and_consistent_source_aliases(self):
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

    def test_measured_run_and_transactional_replacement(self):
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
                result = json.loads(session.run().to_json())
                self.assertEqual(result["status"], "Completed")
                self.assertEqual(len(result["grants"]), 1)
