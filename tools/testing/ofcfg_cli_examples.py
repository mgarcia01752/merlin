#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise classified upstream example inputs through a freshly built MERLIN CLI."""
from __future__ import annotations
from collections.abc import Sequence
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / 'docs/development/features/simplified-ofdma/examples.json'
# The upstream API's finite runtime is at most five minutes. Allow local export time.
PROCESS_TIMEOUT_SECONDS = 320


def invoke(executable: Path, operation: str, source: Path, destination: Path, flags: Sequence[str] = (), reject: bool = False) -> dict[str, object] | str:
    """Run one CLI process and verify its exit, stream and new-file contract."""
    environment = os.environ.copy()
    environment.pop('RUST_LOG', None)
    result = subprocess.run([str(executable), 'upstream', operation, '--input', str(source),
                             '--output', str(destination), *flags], capture_output=True, env=environment,
                            timeout=PROCESS_TIMEOUT_SECONDS)
    if result.stdout or (result.returncode != 0) != reject:
        raise RuntimeError(f'{operation} {source}: exit {result.returncode}\n{result.stderr.decode()}')
    if reject:
        if destination.exists():
            raise RuntimeError(f'Rejected {operation} created {destination}')
        return result.stderr.decode()
    return json.loads(destination.read_bytes())


def exercise(executable: Path, workflow: str, path: Path, scratch: Path) -> dict[str, int | str]:
    """Check the classified input with the public operation and its independent output contract."""
    raw = path.read_bytes()
    if workflow in ('basic', 'canonical', 'measured'):
        if workflow == 'basic':
            recipe = json.loads(raw)
            canonical = invoke(executable, 'build', path, scratch / 'canonical.json')
            assert canonical['format'] == 'merlin.upstream.configuration'
            for profile in recipe['iuc_profiles']:
                iuc = profile['iuc']
                view = invoke(executable, 'inspect-profile', path, scratch / f'iuc-{iuc}.json',
                              ('--iuc', str(iuc)))
                assert view['iuc'] == iuc and view['selected_iuc'] == recipe['simulation']['selected_iuc']
                assert view['groups']
        if workflow != 'measured':
            preview = invoke(executable, 'preview', path, scratch / 'preview.json')
            assert preview['source_bits'] > 0 and 'grants' not in preview
        operation = 'measured' if workflow == 'measured' else 'run'
        report = invoke(executable, operation, path, scratch / 'report.json')
        assert report['reference_recovered'] and report['bit_errors'] == 0
        assert report['compared_source_bits'] == report['generated_source_bits'] > 0
        return {'operation': operation, 'compared_source_bits': report['compared_source_bits']}
    if workflow == 'controls':
        for operation in ('preview', 'run'):
            diagnostic = invoke(executable, operation, path, scratch / 'rejected.json', reject=True)
            assert 'UnsupportedCapability' in diagnostic and 'configuration.execution_mode' in diagnostic
        return {'operation': 'preview/run', 'rejection': 'UnsupportedCapability'}
    if workflow in ('ucd', 'rxmer', 'pre_eq'):
        source = path
        if path.suffix == '.hex':
            source = scratch / 'original.bin'
            source.write_bytes(bytes.fromhex(raw.decode()))
        operation = workflow.replace('_', '-')
        decoded = invoke(executable, operation, source, scratch / 'capture.json')
        assert decoded
        return {'operation': operation, 'source_bytes': source.stat().st_size}
    # A matching filename or .merlin.json suffix cannot route metadata or saved projects as configurations.
    invoke(executable, 'preview', path, scratch / 'rejected.json', reject=True)
    return {'operation': 'preview', 'rejection': 'wrong loader'}


def main() -> None:
    """Execute the catalog's CLI workflows and retain one record per real input."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', type=Path, required=True, help='Built ofdm-fec executable')
    parser.add_argument('--output', type=Path, required=True, help='New directory for the result index')
    options = parser.parse_args()
    if not __debug__:
        parser.error('Example acceptance requires Python assertions enabled.')
    binary = options.cli.resolve(strict=True)
    options.output.mkdir(parents=True, exist_ok=False)
    workflows = {'basic', 'canonical', 'measured', 'controls', 'ucd', 'rxmer', 'pre_eq',
                 'project', 'basic_project', 'generate', 'design', 'sidecar', 'bundle'}
    results = []
    for group in json.loads(CATALOG.read_bytes())['groups']:
        if group['workflow'] not in workflows:
            continue
        for filename in group['files']:
            relative = Path(group['directory']) / filename
            with tempfile.TemporaryDirectory(dir=options.output) as directory:
                try:
                    evidence = exercise(binary, group['workflow'], ROOT / relative, Path(directory))
                except (AssertionError, KeyError) as error:
                    raise RuntimeError(f"Unexpected {group['workflow']} output for {relative}") from error
            results.append({'file': relative.as_posix(), 'workflow': group['workflow'], **evidence})
    with (options.output / 'results.json').open('x', encoding='utf-8') as record:
        json.dump(results, record, indent=2)
        record.write('\n')
    print(f'Validated {len(results)} upstream CLI inputs. Results in {options.output}/results.json')


if __name__ == '__main__':
    main()
