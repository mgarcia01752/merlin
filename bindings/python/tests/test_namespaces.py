#
# Copyright 2026 DOCSIS OFDM Channel Sim contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Installed native namespaces, legacy imports, typing and shared cancellation."""
import ast
import importlib
import importlib.util
import inspect
import json
from pathlib import Path
import pkgutil
import sys
import threading
import time
import unittest

import merlin
from merlin import common, downstream, upstream
from merlin import types as domain_types

ROOT = Path(__file__).resolve().parents[3]


def stub_default(expression: ast.expr) -> object:
    """Resolve a literal default or the string enum member declared in the native stub."""
    if isinstance(expression, ast.Attribute) and ast.unparse(expression.value) == "SpectrumWindow":
        return common.SpectrumWindow[expression.attr].value
    return ast.literal_eval(expression)


class NamespaceImports(unittest.TestCase):
    """Exercise installed namespace discovery, legacy imports and common cancellation."""
    def test_installed_imports_and_legacy_identity(self) -> None:
        """Real files load outside the checkout and old classes retain identity."""
        native = importlib.import_module("merlin._native")
        self.assertTrue(Path(native.__file__).resolve().is_relative_to(Path(sys.prefix).resolve()))
        self.assertTrue(str(native.__file__).endswith(('.so', '.pyd')))
        legacy = importlib.import_module('merlin.merlin')
        for name in downstream.__all__:
            self.assertIs(getattr(merlin, name), getattr(downstream, name), name)
            self.assertIs(getattr(legacy, name), getattr(downstream, name), name)
        self.assertIs(merlin.Simulation, merlin.Merlin)
        self.assertIs(common.RunControl, merlin.RunControl)
        self.assertIs(common.ErrorCode, merlin.ErrorCode)
        self.assertIs(upstream.ErrorCode, common.ErrorCode)
        self.assertEqual(merlin.Simulation.__module__, 'merlin')
        self.assertEqual(upstream.Simulation.__module__, 'merlin.upstream')
        self.assertIsNot(upstream.Simulation, downstream.Simulation)
        with self.assertRaises(upstream.ApiError) as missing:
            upstream.Simulation().preview()
        self.assertEqual(missing.exception.code, common.ErrorCode.MissingSetting)
        self.assertEqual(missing.exception.legacy_code, 'MissingSetting')
        self.assertEqual(missing.exception.engine_code, 'MissingSetting')
        self.assertIsNone(missing.exception.field)
        self.assertIsNone(missing.exception.offset)

    def test_loading_shannon_minimum(self) -> None:
        """The shared native reference reports a gross AWGN floor for each positive loading."""
        self.assertIsNone(common.minimum_snr_db(domain_types.BitsPerCell(0)))
        for bits, expected in [(2, 4.7712125472), (4, 11.7609125906), (8, 24.0654018043)]:
            floor = common.minimum_snr_db(domain_types.BitsPerCell(bits))
            self.assertIsNotNone(floor)
            assert floor is not None
            self.assertAlmostEqual(floor, expected, places=8)

    def test_cmts_draft_and_transmitter_admission(self) -> None:
        """Check new, restored, and invalid identities through the native Rust admission."""
        tx = downstream.TransmissionConfiguration()
        recipe = tx.synthetic_cmts_draft()
        decoded = json.loads(recipe)
        self.assertEqual(decoded["mac_address"][0] & 3, 2)
        tx.check_cmts_channel(recipe)
        tx.check_cmts_transmitter(recipe)
        decoded["mac_address"] = [0] * 6
        invalid = json.dumps(decoded).encode()
        for check in (tx.check_cmts_channel, tx.check_cmts_transmitter):
            with self.assertRaisesRegex(downstream.ApiError, "all zeros"):
                check(invalid)
        self.assertIsInstance(tx.design_cmts(invalid), downstream.DesignedChannel)

    def test_manual_cmts_export_preserves_physical_roles(self) -> None:
        """Build both spacings and recover the original physical profile through the binary decoder."""
        for spacing, plc_center in [("25000", 410_987_500), ("50000", 410_975_000)]:
            settings = json.loads(downstream.TransmissionConfiguration().to_json())
            settings["subcarrier_spacing"] = spacing
            tx = downstream.TransmissionConfiguration.from_json(json.dumps(settings).encode())
            recipe = {"zero_hz": 400_000_000, "channel_id": 1, "mac_address": [0] * 6,
                      "epoch": 0, "profile_id": 0, "coverage": None, "base": "Qam256",
                      "plc_reference": "group_center", "plc_hz": plc_center,
                      "excluded_centers_hz": [], "exclusions": [], "spans": []}
            channel = tx.design_cmts(json.dumps(recipe).encode())
            self.assertIsInstance(channel.ocd, downstream.OCD)
            bandwidth = tx.profile_bandwidth(json.dumps(recipe).encode())
            self.assertLess(bandwidth["data_hz"], bandwidth["occupied_hz"])
            self.assertGreater(bandwidth["pilot_hz"], 0)
            self.assertEqual(bandwidth["loadings"][0]["bits_per_cell"], 8)
            self.assertEqual(bandwidth["gross_bps"], bandwidth["loadings"][0]["gross_bps"])
            self.assertEqual(tx.nearest_plc(json.dumps(recipe).encode()), plc_center)
            profile = channel.dpd
            encoded = profile.to_pnm_bytes(downstream.CaptureTime(0))
            self.assertEqual(tx.profile_pnm(json.dumps(recipe).encode()), encoded)
            catalog_recipe = {**recipe, "other_profiles": [
                {"profile_id": i, "base": "Qam64", "spans": []} for i in range(1, 8)
            ]}
            complete = tx.profile_pnm(json.dumps(catalog_recipe).encode())
            for profile_id in range(8):
                loaded = downstream.DPD.from_bytes("all.bin", complete, downstream.ProfileId(profile_id))
                self.assertEqual(loaded.grid, profile.grid)
            self.assertEqual(encoded[:6], b"PNN\x0a\x01\x00")
            imported = downstream.DPD.from_bytes("synthetic.bin", encoded, downstream.ProfileId(0))
            self.assertEqual(imported.grid, profile.grid)
            self.assertEqual([(c["carrier_type"], c["bit_loading"]) for c in imported.carriers],
                             [(c["carrier_type"], c["bit_loading"]) for c in profile.carriers])

    def test_skip_modulation_recipe_and_export(self) -> None:
        """Recover the physical main/skip pair from the actual exported profile."""
        tx = downstream.TransmissionConfiguration()
        recipe = json.loads(tx.synthetic_cmts_draft())
        first_hz = 425_025_000
        end_hz = 450_000_000
        recipe["spans"] = [{"band": {"start_hz": first_hz, "end_hz": end_hz},
                            "modulation": "Qam64", "skip_modulation": "Qam1024", "label": ""}]
        packed = json.dumps(recipe).encode()
        tx.check_cmts_transmitter(packed)
        imported = downstream.DPD.from_bytes("skip.bin", tx.profile_pnm(packed), downstream.ProfileId(0))
        grid = imported.grid
        observed = set()
        for offset, carrier in enumerate(imported.carriers):
            frequency = grid["zero_frequency_hz"] + (grid["first_subcarrier_index"] + offset) * grid["spacing_hz"]
            if first_hz <= frequency < end_hz and carrier["carrier_type"] == "data":
                relative = (frequency - first_hz) // grid["spacing_hz"]
                self.assertEqual(carrier["bit_loading"], (6, 10)[relative % 2])
                observed.add(carrier["bit_loading"])
        self.assertEqual(observed, {6, 10})

    def test_public_exports_and_domain_owners(self) -> None:
        """Verify every advertised name and the native origin of the window wire values."""
        for namespace in (merlin, downstream, upstream, common, merlin.merlin):
            self.assertEqual(len(namespace.__all__), len(set(namespace.__all__)))
            for export in namespace.__all__:
                self.assertTrue(hasattr(namespace, export), (namespace.__name__, export))
        self.assertEqual(domain_types.SampleRateHz.__module__, 'merlin.types')
        self.assertEqual(domain_types.SampleRateHz(1024), 1024)
        window_default = inspect.signature(upstream.BatchReport.windowed_spectrum).parameters["window"].default
        self.assertEqual(window_default, "Hann")
        self.assertIs(common.SpectrumWindow(window_default.lower()), common.SpectrumWindow.HANN)
        self.assertEqual([member.value for member in common.SpectrumWindow],
                         list(vars(importlib.import_module("merlin._native"))["_spectrum_window_keys"]))

    def test_discovery_and_typing_payload(self) -> None:
        """Installed files expose real import specs, discovery and PEP561 metadata."""
        package = Path(merlin.__file__).parent
        discovered = {entry.name for entry in pkgutil.iter_modules(merlin.__path__)}
        for name in ('downstream', 'upstream', 'common', 'merlin'):
            self.assertIn(name, discovered)
            spec = importlib.util.find_spec('merlin.' + name)
            self.assertIsNotNone(spec)
            self.assertEqual(Path(spec.origin).suffix, '.py')
            self.assertTrue((package / (name + '.pyi')).is_file())
        self.assertTrue((package / '__init__.pyi').is_file())
        self.assertTrue((package / 'py.typed').is_file())
        binaries = [p for p in package.iterdir() if p.suffix in ('.so', '.pyd')]
        self.assertEqual(len(binaries), 1)
        self.assertTrue(binaries[0].name.startswith('_native.'))

    def test_common_control_bridge(self) -> None:
        """Cancelling the common token releases a real paused native worker."""
        shared = common.RunControl()
        control = upstream.RunControl(cancellation=shared)
        self.assertFalse(shared.is_cancelled())
        self.assertFalse(control.is_cancelled())
        control.pause()
        session = upstream.Simulation()
        session.configure_json((ROOT / 'examples/cli/upstream/us-50khz.json').read_bytes())
        reports = []
        failures = []
        def run() -> None:
            """Capture the result of the upstream run wrapped by a common cancellation token."""
            try:
                reports.append(session.run_with_control(control))
            except BaseException as failure:
                failures.append(failure)
        worker = threading.Thread(target=run)
        worker.start()
        deadline = time.monotonic() + 5
        while json.loads(control.progress_json())['status'] != 'Paused':
            self.assertLess(time.monotonic(), deadline)
            time.sleep(0.001)
        self.assertEqual(json.loads(control.progress_json())['emitted_samples'], 0)
        shared.cancel()
        worker.join(5)
        self.assertFalse(worker.is_alive())
        self.assertEqual(failures, [])
        self.assertTrue(shared.is_cancelled())
        self.assertTrue(control.is_cancelled())
        self.assertEqual(reports[0].status, 'Cancelled')
        self.assertEqual(reports[0].generated_source_bits, 0)
        original = reports[0].to_json()
        self.assertTrue(session.run().reference_recovered)
        self.assertEqual(reports[0].to_json(), original)
        another = common.RunControl()
        upstream.RunControl(another).cancel()
        self.assertTrue(another.is_cancelled())

    def test_stub_signatures_and_root_alias(self) -> None:
        """Declarations preserve every parameter/default of callable native exports."""
        for module, name in [(merlin, '__init__.pyi'), (upstream, 'upstream.pyi'), (common, 'common.pyi')]:
            tree = ast.parse(Path(merlin.__file__).with_name(name).read_text(encoding="utf-8"))
            for cls in (item for item in tree.body if isinstance(item, ast.ClassDef)):
                value = getattr(module, cls.name)
                for item in cls.body:
                    if isinstance(item, ast.AnnAssign) and ast.unparse(item.annotation).startswith("ClassVar["):
                        self.assertTrue(hasattr(value, ast.unparse(item.target)), (cls.name, ast.unparse(item.target)))
                    if not isinstance(item, ast.FunctionDef):
                        continue
                    if any(isinstance(d, ast.Name) and d.id == 'property' for d in item.decorator_list):
                        self.assertTrue(hasattr(value, item.name), (cls.name, item.name))
                        continue
                    target = value if item.name == '__init__' else getattr(value, item.name)
                    actual = inspect.signature(target)
                    expected = [*item.args.posonlyargs, *item.args.args]
                    if item.name == '__init__':
                        expected = expected[1:]
                    expected += item.args.kwonlyargs
                    self.assertEqual(list(actual.parameters), [a.arg for a in expected], (cls.name, item.name))
                    defaults = [inspect.Parameter.empty] * (len(item.args.posonlyargs) + len(item.args.args) - len(item.args.defaults))
                    defaults += [stub_default(v) for v in item.args.defaults]
                    if item.name == '__init__':
                        defaults = defaults[1:]
                    defaults += [inspect.Parameter.empty if v is None else stub_default(v) for v in item.args.kw_defaults]
                    for parameter, declared in zip(actual.parameters.values(), defaults, strict=True):
                        if declared is Ellipsis:
                            self.assertIsNot(parameter.default, inspect.Parameter.empty,
                                             (cls.name, item.name, parameter.name))
                        else:
                            self.assertEqual(parameter.default, declared, (cls.name, item.name, parameter.name))
        self.assertIs(merlin.Merlin, merlin.Simulation)
