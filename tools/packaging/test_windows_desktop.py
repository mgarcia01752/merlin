#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Desktop MSI identity, safety, shortcuts and native runtime staging contracts."""
from __future__ import annotations
from collections.abc import Sequence
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import struct
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from unittest.mock import patch
from common import ROOT, version
from notices import NOTICE_DOCUMENTS, stage_inventory
from asset_names import asset_name
from windows_desktop import ARTWORK, NS, UPGRADE_CODE, author, identifier, package, smoke

NAMESPACE = {'w': NS}


class WindowsDesktopTests(unittest.TestCase):
    """Check Windows desktop installer authoring and staged payload behavior."""

    def test_windows_validation_starts_independently_and_runs_on_cache_hits(self) -> None:
        """Keep preflight and native checks mandatory while allowing parallel execution."""
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        build = workflow.split('\n  windows-desktop:\n', 1)[1].split('\n  windows-installer:\n', 1)[0]
        self.assertNotRegex(build, r'(?m)^    (needs|if):')
        self.assertIn('\n  preflight:\n', workflow)
        self.assertIn("path: local/qt\n          key: qt-sdk-windows-", build)
        self.assertIn("path: local/release-sources\n          key: qt-notices-windows-", build)
        self.assertIn('workspaces: apps/qt', build)
        self.assertNotIn('apps/qt/target', build)
        self.assertNotIn('cache-hit', build)
        self.assertIn('Validate adapter, QML and native UI build\n'
                      '        run: ./scripts/windows/qt-desktop.ps1 check', build)

    def test_installer_job_reuses_the_checksummed_release_artifact(self) -> None:
        """Exercise the workflow handoff and reject changed MSI bytes before installation."""
        workflow = (ROOT / '.github/workflows/ci.yml').read_text()
        sections = re.split(r'^  ([\w-]+):\s*$', workflow.split('\njobs:\n', 1)[1], flags=re.M)
        jobs = dict(zip(sections[1::2], sections[2::2]))
        build, install = jobs['windows-desktop'], jobs['windows-installer']
        artifact = 'merlin-assets-desktop-windows-amd64'
        self.assertIn(f'name: {artifact}\n          path: dist/windows-desktop/', build)
        release_or_review = ("(inputs.release && github.ref_type == 'tag') || "
                             "(github.event_name == 'workflow_dispatch' && inputs.windows_msi_review)")
        self.assertIn(release_or_review, build)
        self.assertIn(f'if: {release_or_review}', install)
        self.assertIn('needs: windows-desktop', install)
        self.assertNotIn('qt-desktop.ps1', install)
        self.assertNotIn('test-installed.ps1', build)
        self.assertIn(f'name: {artifact}\n          path: dist/download/{artifact}', install)
        command = next(line.strip().removeprefix('run: ') for line in install.splitlines()
                       if 'run: python tools/packaging/collect_release.py' in line)
        self.assertLess(install.index(command), install.index('run: ./scripts/windows/test-installed.ps1'))
        release = (ROOT / '.github/workflows/release.yml').read_text()
        self.assertIn('publish:\n    needs:\n      - version\n      - validate', release)
        self.assertIn(artifact, release)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            artifact_dir = root / 'dist/download' / artifact
            artifact_dir.mkdir(parents=True)
            name = asset_name('desktop', version(), 'windows', 'amd64', 'msi')
            msi = artifact_dir / name
            contents = b'Windows installer fixture'
            digest = hashlib.sha256(contents).hexdigest()
            (artifact_dir / 'SHA256SUMS').write_text(f'{digest}  {name}\n', encoding='ascii')
            _, script, *args = shlex.split(command)
            verify = [sys.executable, str(ROOT / script), *args]
            destination = root / 'dist/windows-desktop'
            msi.write_bytes(b'altered')
            failure = subprocess.run(verify, cwd=root, capture_output=True, text=True)
            self.assertNotEqual(failure.returncode, 0)
            self.assertIn('checksum mismatch', failure.stderr)
            self.assertFalse(destination.exists())
            msi.write_bytes(contents)
            subprocess.run(verify, cwd=root, check=True)
            self.assertEqual((destination / name).read_bytes(), contents)

    def test_stable_components_upgrade_icon_and_unchecked_shortcut(self) -> None:
        """Adding a file must not change identities for existing installed paths."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            payload = root / 'payload'
            (payload / 'qml').mkdir(parents=True)
            (payload / 'merlin-qt.exe').write_bytes(b'synthetic executable')
            (payload / 'qml/Module.dll').write_bytes(b'synthetic module')
            (payload / "notices").mkdir()
            stage_inventory(ROOT, payload / "notices")
            first = author(payload, root / 'first.wxs', '0.2.0')
            (payload / 'a.txt').write_text('new file', encoding='ascii')
            second = author(payload, root / 'second.wxs', '0.2.1')
            original = ET.parse(first)
            updated = ET.parse(second)
            shipped = {Path(node.attrib['Source']) for node in original.findall('.//w:File', NAMESPACE)}
            for name in NOTICE_DOCUMENTS:
                self.assertIn(payload / 'notices' / name, shipped)
            for relative in ('merlin-qt.exe', 'qml/Module.dll'):
                query = f".//w:Component[@Id='{identifier(Path(relative))}']"
                self.assertEqual(original.find(query, NAMESPACE).attrib,
                                 updated.find(query, NAMESPACE).attrib)
            product = original.find('w:Product', NAMESPACE)
            self.assertEqual(product.attrib['UpgradeCode'], UPGRADE_CODE)
            self.assertNotEqual(UPGRADE_CODE, __import__('windows').UPGRADE_CODE)
            self.assertIsNotNone(product.find('w:MajorUpgrade', NAMESPACE))
            self.assertEqual(product.find("w:Icon[@Id='ApplicationIcon.ico']", NAMESPACE).attrib['SourceFile'], str(ARTWORK / 'merlin.ico'))
            self.assertEqual(product.find("w:Property[@Id='ARPPRODUCTICON']", NAMESPACE).attrib['Value'],
                             'ApplicationIcon.ico')
            for shortcut in product.findall('.//w:Shortcut', NAMESPACE):
                self.assertEqual(shortcut.attrib['Icon'], 'ApplicationIcon.ico')
            choice = product.find("w:Property[@Id='DESKTOP_SHORTCUT']", NAMESPACE)
            self.assertEqual(choice.attrib, {'Id': 'DESKTOP_SHORTCUT', 'Secure': 'yes'})
            self.assertEqual(product.find(".//w:Component[@Id='DesktopShortcut']/w:Condition", NAMESPACE).text,
                             'DESKTOP_SHORTCUT = "1"')
            self.assertIsNotNone(product.find(".//w:Control[@Type='CheckBox'][@Property='DESKTOP_SHORTCUT']", NAMESPACE))
            self.assertIsNotNone(product.find(".//w:Shortcut[@Id='MenuLink']", NAMESPACE))
            with self.assertRaises(FileExistsError):
                author(payload, first, '0.2.0')

    def test_invalid_msi_versions_case_collisions_and_existing_output_reject(self) -> None:
        """Unsafe versions/Windows filename aliases cannot become an MSI payload."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'merlin-qt.exe').touch()
            for number in ('256.0.0', '0.256.0', '1.0.65536', '01.0.0', '../0.1.0'):
                with self.assertRaises(ValueError):
                    author(root, root / 'out.wxs', number)
            (root / 'A.txt').touch()
            (root / 'a.txt').touch()
            with self.assertRaises(ValueError):
                author(root, root / 'out.wxs', '0.2.0')
            sentinel = root / 'keep'
            sentinel.write_bytes(b'keep')
            with self.assertRaises(FileExistsError):
                package(root / 'missing', root / 'sdk', root / 'crt', root)
            self.assertEqual(sentinel.read_bytes(), b'keep')

    def test_native_payload_deploys_qml_crt_notices_and_only_desktop_asset(self) -> None:
        """Mock only native tools; execute the real authoring/staging pipeline."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / 'merlin-qt.exe'
            binary.write_bytes(b'fixture')
            crt = root / 'crt'
            crt.mkdir()
            for name in ('msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll'):
                (crt / name).write_bytes(b'CRT fixture')
            output = root / 'assets'
            calls = []
            def run(arguments: Sequence[str | Path], **kwargs: object) -> None:
                """Record the simulated packaging command used by the Windows desktop test."""
                calls.append(arguments)
                if str(arguments[0]).endswith('windeployqt.exe'):
                    stage = Path(arguments[-1]).parent
                    for name in ('Qt6Core.dll', 'Qt6Quick.dll', 'platforms/qwindows.dll'):
                        path = stage / name
                        path.parent.mkdir(parents=True, exist_ok=True)
                        path.write_bytes(b'Qt fixture')
                if str(arguments[0]).endswith('light.exe'):
                    Path(arguments[arguments.index('-out') + 1]).write_bytes(b'MSI fixture')
            def populate(stage: Path) -> None:
                """Populate the mock desktop staging directory for installer verification."""
                (stage / 'notices').mkdir()
            def check_output(arguments: Sequence[str | Path], **kwargs: object) -> str:
                """Return the fixture tool output requested by the Windows packaging helper."""
                return '6.8.3\n' if '-query' in arguments else f'MERLIN {__import__("common").version()}\n'
            with patch('windows_desktop.platform.system', return_value='Windows'), \
                    patch('windows_desktop.platform.machine', return_value='AMD64'), \
                    patch('windows_desktop.subprocess.run', side_effect=run), \
                    patch('windows_desktop.subprocess.check_output', side_effect=check_output), \
                    patch('windows_desktop.populate', side_effect=populate), \
                    patch('windows_desktop.smoke') as smoke_check:
                artifact = package(binary, root / 'sdk', crt, output)
            self.assertEqual({p.name for p in output.iterdir()}, {artifact.name, 'SHA256SUMS'})
            self.assertEqual(artifact.name, asset_name('desktop', __import__('common').version(), 'windows', 'amd64', 'msi'))
            self.assertIn('--qmldir', calls[0])
            self.assertTrue((root / 'assets-stage/msvcp140.dll').is_file())
            self.assertTrue((root / 'assets-stage/notices/wix-ui-LICENSE.txt').is_file())
            smoke_check.assert_called_once()
            self.assertIn(hashlib.sha256(artifact.read_bytes()).hexdigest(), (output / 'SHA256SUMS').read_text())

    def test_smoke_uses_windows_environment_keys_and_rejects_qml_errors(self) -> None:
        """Windows environment copies uppercase keys; SDK paths cannot leak in."""
        with tempfile.TemporaryDirectory() as directory:
            payload = Path(directory)
            examples = payload / 'files/examples/workbench'
            examples.mkdir(parents=True)
            directional = 'downstream/one.merlin.json'
            combined = 'combined/both.merlin.json'
            (examples / 'manifest.json').write_text(json.dumps({
                'bundles': [{'workbench': directional}],
                'combined_projects': [combined],
            }), encoding='utf-8')
            with patch.dict(os.environ, {'SYSTEMROOT': 'C:/Windows', 'PATH': 'developer-sdk',
                                         'QT_PLUGIN_PATH': 'developer-plugins', 'QT_QUICK_CONTROLS_STYLE': 'Windows'}, clear=True), \
                    patch('windows_desktop.subprocess.check_output', return_value=f'MERLIN {version()}\n'), \
                    patch('windows_desktop.subprocess.run') as run:
                run.return_value.stderr = ''
                run.return_value.stdout = 'MERLIN_QT_STYLE=Fusion\n'
                smoke(payload)
                opened = [call.args[0][-1] for call in run.call_args_list
                          if '--check-workbench' in call.args[0]]
                self.assertCountEqual(opened, [str(examples / directional), str(examples / combined)])
                for call in run.call_args_list:
                    environment = call.kwargs['env']
                    self.assertNotIn('developer-sdk', environment['PATH'])
                    self.assertNotIn('QT_PLUGIN_PATH', environment)
                    self.assertNotIn('QT_QUICK_CONTROLS_STYLE', environment)
                    self.assertEqual(environment['QT_QPA_PLATFORM'], 'windows')
                run.return_value.stdout = 'MERLIN_QT_STYLE=Windows\n'
                with self.assertRaisesRegex(ValueError, 'did not select Fusion'):
                    smoke(payload)
                run.return_value.stdout = 'MERLIN_QT_STYLE=Fusion\n'
                run.return_value.stderr = 'A required QML module is not installed'
                with self.assertRaises(ValueError):
                    smoke(payload)

    def test_branding_formats_sizes_and_source_provenance(self) -> None:
        """Installer assets have the exact native dimensions and verified origin."""
        data = (ARTWORK / 'merlin.ico').read_bytes()
        reserved, kind, count = struct.unpack_from('<HHH', data)
        self.assertEqual((reserved, kind), (0, 1))
        sizes = {data[6 + 16 * index] or 256 for index in range(count)}
        self.assertEqual(sizes, {16, 20, 24, 32, 40, 48, 64, 128, 256})
        for name, expected in [('banner.bmp', (493, 58)), ('dialog.bmp', (493, 312))]:
            data = (ARTWORK / name).read_bytes()
            self.assertEqual(data[:2], b'BM')
            self.assertEqual(struct.unpack_from('<ii', data, 18), expected)
            self.assertEqual(struct.unpack_from('<H', data, 28)[0], 24)
        provenance = json.loads((ARTWORK / 'provenance.json').read_text())
        self.assertEqual(hashlib.sha256((ROOT / provenance['source']).read_bytes()).hexdigest(), provenance['source_sha256'])
        for name, digest in provenance['outputs'].items():
            self.assertEqual(hashlib.sha256((ARTWORK / name).read_bytes()).hexdigest(), digest)
