#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Export and independently decode actual upstream viewer artifacts on a private X desktop."""
from __future__ import annotations
from full_width_review import NativePicker
from review_types import ReviewRecord
import argparse
import hashlib
import json
import os
from pathlib import Path
import time

from merlin.upstream import RxmerCapture, SyntheticRxmerCapture

from full_width_review import (
    KEY_SETTLE_SECONDS, PICKER_DEADLINE_SECONDS, POLL_SECONDS, ROOT,
    X11_CURRENT_TIME, X11_REVERT_TO_PARENT, write_json,
)
from iuc_selection_review import MEASUREMENTS, PROJECTS, decoded_project, digest, read, require
from native_review_session import session

DEADLINE_SECONDS = 5 * 60
EXPORT_TITLE = 'Export CMTS RxMER PNM'
BINARY_NAME = 'synthetic-cmts-rxmer.bin'
SIDECAR_SUFFIX = '.merlin.json'
COLLISION_CONTENT = b'pre-existing sidecar\n'


def choose(picker: NativePicker, tag: str, title: str, path: Path | None, output: Path) -> None:
    """Photograph the actual OS save chooser, send Escape or submit the chosen destination."""
    if tag not in ('cancel', 'original'):
        picker.select(title, path)
        return
    deadline = time.monotonic() + PICKER_DEADLINE_SECONDS
    while not (window := picker.locate(title)):
        require(time.monotonic() < deadline, f'Picker timed out: {title}')
        time.sleep(POLL_SECONDS)
    picker.x.XSetInputFocus(picker.display, window, X11_REVERT_TO_PARENT, X11_CURRENT_TIME)
    picker.x.XFlush(picker.display)
    time.sleep(KEY_SETTLE_SECONDS)
    if tag == 'cancel':
        picker.press('Escape')
    else:
        # Pillow captures the configured X desktop, including the separate native chooser.
        from PIL import ImageGrab
        ImageGrab.grab(xdisplay=os.environ['DISPLAY']).save(output / 'destination.png')
        picker.select(title, path)


def with_missing_carrier(master: Path, output: Path, spacing: int) -> Path:
    """Add one unavailable guard-side sample before the unchanged measured band using the Rust generator."""
    document = read(master)
    measured = json.loads(document['contents']['input']['document'])
    recipe = read(MEASUREMENTS / f'{spacing}khz/provenance.json')['request']
    readings = RxmerCapture.from_pnm(bytes(measured['rxmer'][0]['bytes'])).readings_db()
    recipe['first_active_subcarrier'] -= 1
    recipe['values'] = {'kind': 'samples', 'readings_db': [None, *readings]}
    capture = SyntheticRxmerCapture.from_json(json.dumps(recipe)).original_bytes()
    measured['rxmer'][0]['bytes'] = list(capture)
    measured['association']['adapter_evidence'] = ('MERLIN synthetic CCAP-OSSI I18 Table 410. '
        'Review fixture with unavailable guard-side carrier. SHA-256 ' + hashlib.sha256(capture).hexdigest() + '.')
    document['contents']['input']['document'] = json.dumps(measured)
    path = output / 'missing-carrier.merlin.json'
    write_json(path, document)
    return path


def verify_outputs(paths: dict[str, Path], master: Path, spacing: int) -> ReviewRecord:
    """Compare physical metadata, each materialized reading and exact saved derivative with native decoding."""
    experiment = decoded_project(master)['contents']['input']['document']
    source = experiment['rxmer'][0]
    original = bytes(source['bytes'])
    original_capture = RxmerCapture.from_pnm(original)
    persisted = decoded_project(paths['save-edited'])['contents']['input']['document']
    edit, = persisted['rxmer_edits']
    require(edit['source_id'] == source['id'], 'Edited source identity changed')
    result = {}
    for tag in ('original','changed','restored','edited','derived'):
        binary = paths[tag].read_bytes()
        decoded = RxmerCapture.from_pnm(binary)
        report = json.loads(decoded.to_json())
        header = report['header']
        sidecar = read(Path(str(paths[tag]) + SIDECAR_SUFFIX))
        derived = tag in ('edited', 'derived')
        expected = bytes(edit['readings']) if derived else original_capture.raw_readings()
        require(header == json.loads(original_capture.to_json())['header'], 'Header or physical geometry changed')
        require(decoded.raw_readings() == expected and decoded.readings_db() == sidecar['readings_db'],
                'Every decoded sample must match the accepted source')
        require((binary == original) != derived and sidecar['header'] == header, 'Incorrect original/derived bytes')
        require(sidecar['binary_sha256'] == digest(paths[tag]) == decoded.original_sha256()
                and sidecar['original_sha256'] == original_capture.original_sha256(), 'Digest mismatch')
        require(sidecar['origin'] == 'synthetic' and str(sidecar['source_id']) == str(source['id']), 'Wrong provenance')
        require(sidecar['source_kind'] == ('derived_pnm' if derived else 'original_pnm'), 'Wrong source kind')
        if derived:
            require(decoded.original_sha256() == edit['derived_sha256'], 'Saved derivative mismatch')
        first = header['first_active_subcarrier']
        step = header['subcarrier_spacing_khz'] * 1000
        zero = header['subcarrier_zero_hz']
        require(step == spacing * 1000 and len(expected) == header['data_length_bytes'], 'Extent/spacing mismatch')
        missing = [first + i for i,value in enumerate(decoded.readings_db()) if value is None]
        require(missing == [first+i for i,value in enumerate(original_capture.readings_db()) if value is None]
                and sidecar['conversion']['missing'] == len(missing), 'Unavailable positions changed')
        result[tag] = {'binary': str(paths[tag]), 'sidecar':str(paths[tag])+SIDECAR_SUFFIX,
            'sha256':decoded.original_sha256(), 'byte_identical_to_original':binary == original,
            'changed_carriers':sum(a != b for a,b in zip(expected, original_capture.raw_readings())),
            'source_id':source['id'], 'samples':len(expected), 'missing_indices':missing,
            'first_index':first,'last_index':first+len(expected)-1,'zero_hz':zero,
            'first_hz':zero+first*step,'last_hz':zero+(first+len(expected)-1)*step,'fft':sidecar['fft_length']}
    require(not paths['collision'].exists()
            and Path(str(paths['collision']) + SIDECAR_SUFFIX).read_bytes() == COLLISION_CONTENT,
            'Failed publication changed an existing destination')
    return result


def run(spacing: int, output: Path, binary: Path, missing: bool) -> None:
    """Exercise the same release desktop controls on a master or explicit missing-carrier companion."""
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    master = PROJECTS / f'{spacing}khz/master.merlin.json'
    if missing:
        master = with_missing_carrier(master, output, spacing)
    before = digest(master)
    paths = {'master':master, 'save':output/'saved.merlin.json', 'save-edited':output/'edited.merlin.json'}
    paths.update({'reopen':paths['save'],'reopen-edited':paths['save-edited']})
    for tag in ('original','changed','restored','edited','derived','collision'):
        (output/tag).mkdir()
        paths[tag] = output/tag/BINARY_NAME
    Path(str(paths['collision']) + SIDECAR_SUFFIX).write_bytes(COLLISION_CONTENT)
    case = f'configured-rxmer-{spacing}'
    command = [str(binary.resolve()), '--iuc-performance-review',case,str(output/'viewer.png')]
    receipt = {'source':str(master),'workbench_sha256':before,'executable_sha256':digest(binary),'feedback':{}}
    complete = False
    try:
        with session(command,output,DEADLINE_SECONDS) as (process,picker,records):
            for marker, data in records:
                if marker == 'RXMER_FILE':
                    tag = data.strip()
                    title = ('Open MERLIN Workbench' if tag in ('master','reopen','reopen-edited')
                             else 'Save MERLIN Upstream Workbench' if tag in ('save','save-edited') else EXPORT_TITLE)
                    choose(picker, tag, title, paths.get(tag), output)
                elif marker == 'RXMER_FEEDBACK':
                    event = json.loads(data)
                    receipt['feedback'][event['tag']] = event['message']
                elif marker == 'RXMER_COMPLETE':
                    complete = data.strip() == case
            require(process.returncode == 0 and complete, f'Review failed. See {output}/native.log')
        require(digest(master) == before, 'Input workbench changed')
        receipt['exports'] = verify_outputs(paths,master,spacing)
        require(not missing or receipt['exports']['derived']['missing_indices'], 'Missing case had no unavailable carrier')
        if not missing:
            require(paths['original'].read_bytes() == (MEASUREMENTS / f'{spacing}khz' / BINARY_NAME).read_bytes(),
                    'Unchanged export differs from the original standalone PNM')
        for image in ('viewer','destination','viewer-original','viewer-collision'):
            require((output/f'{image}.png').stat().st_size > 0, f'Missing {image} capture')
        receipt['passed'] = True
    finally:
        write_json(output/'results.json',receipt)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('spacing', type=int, choices=(25,50))
    parser.add_argument('output',type=Path)
    parser.add_argument('--binary', type=Path, default=ROOT/'apps/qt/target/release/merlin-qt')
    parser.add_argument('--missing',action='store_true')
    arguments = parser.parse_args()
    run(arguments.spacing,arguments.output,arguments.binary,arguments.missing)
