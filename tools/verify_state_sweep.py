"""Check the locked Windows release against independent CSPICE state vectors."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import platform
import random
import struct
import subprocess
import sys

import spiceypy as spice

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'target/strict-verification'
PAIRS = [(301, 399), (399, 10), (10, 301), (4, 399), (5, 3), (1, 0), (9, 10)]
CORRECTIONS = 'NONE LT LT+S CN CN+S XLT XLT+S XCN XCN+S'.split()


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def main():
    baseline = json.loads((ROOT / 'docs/science/baseline.json').read_text())
    report = json.loads((DEST / 'report.json').read_text())
    exe = DEST / 'cargo/release/wgc_geometry.exe'
    spk = ROOT / 'target/kernels/de442.bsp'
    oracle = baseline['native_sweep']
    if not report['release_qualified'] or digest(exe) != report['release_binary_sha256'][exe.name]:
        raise RuntimeError('Unqualified Release executable')
    if digest(spk) != oracle['kernel'] or spice.tkvrsn('TOOLKIT') != oracle['version'] or spice.__version__ != oracle['spiceypy']:
        raise RuntimeError('Reference environment differs from the baseline')
    randomizer = random.Random(20261221)
    epochs = [0., -1., 1., 757339269.1839061] + [randomizer.uniform(-1.5e9, 1.5e9) for _ in range(64)]
    cases = [(t, o, et, c) for t, o in PAIRS for et in epochs for c in CORRECTIONS]
    if len(cases) != 4284:
        raise RuntimeError('State coverage changed')
    env = {k:v for k,v in os.environ.items() if not k.startswith('STKCRAFT_')}
    env['STKCRAFT_SPK'] = str(spk)
    payload = ''.join('%s,%s,%s,%s\n' % case for case in cases)
    result = subprocess.run([str(exe), 'state'], input=payload, env=env, text=True,
                            capture_output=True, check=True, cwd=ROOT)
    differences = []
    spice.kclear()
    try:
        spice.furnsh(str(spk))
        for case, row in zip(cases, result.stdout.splitlines(), strict=True):
            t, o, et, correction = case
            fields = row.split(',')
            if len(fields) != 14 or (int(fields[0]), int(fields[1]), float(fields[2]), fields[3]) != case:
                raise RuntimeError(f'Unexpected state row for {case}')
            state, light_time = spice.spkez(t, et, 'J2000', correction, o)
            for index, (reference, value) in enumerate(zip([*state, light_time], map(float, fields[4:11]), strict=True)):
                if struct.pack('>d', reference) != struct.pack('>d', value):
                    differences.append([case, index, float(reference).hex(), value.hex()])
    finally:
        spice.kclear()
    evidence = dict(rows=len(cases), cells=7*len(cases), differences=differences,
                    kernel=oracle['kernel'], binary=digest(exe), python=sys.version,
                    platform=platform.platform(), processor=platform.processor(),
                    rustc=subprocess.check_output(['rustc','-vV'], text=True),
                    toolkit=oracle['version'], spiceypy=spice.__version__)
    (DEST / 'state-sweep.json').write_text(json.dumps(evidence, indent=2)+'\n', encoding='utf8')
    print(f"{len(cases)} rows, {7*len(cases)} cells, {len(differences)} differences")
    return int(bool(differences))


if __name__ == '__main__':
    sys.exit(main())
