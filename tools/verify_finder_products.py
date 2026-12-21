"""Compare complete search windows and error symbols for the product matrix."""

import argparse
import hashlib
import json
import os
import platform
import subprocess
from pathlib import Path

from verify_boundary_matrix import ROOT, bits, parse


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin-dir", type=Path, default=Path("target/release"))
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    raw = (ROOT / "docs/science/finder-products-n0067.json").read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != "ba409875c98aefb55831e67feb3e2110aeba202168bd2aa4f72f4f1dcd8ee1fb":
        raise ValueError("Finder fixture changed")
    rows = json.loads(raw)
    if args.native:
        from capture_finder_products import capture

        if json.dumps(capture()) != json.dumps(rows):
            raise ValueError("CSPICE product matrix differs")
    fk = json.loads(
        (ROOT / "docs/review-2026-11-11/wgc-kernel-fk-provenance.json").read_bytes()
    )
    exe = args.bin_dir / ("wgc_gf.exe" if os.name == "nt" else "wgc_gf")
    env = {k: v for k, v in os.environ.items() if not k.startswith("STKCRAFT_")}
    env.update(
        STKCRAFT_SPK="target/kernels/de442.bsp",
        STKCRAFT_LSK="target/kernels/naif0012.tls",
    )
    cmd = [
        str(exe),
        "target/kernels/pck00011.tpc,target/kernels/mars_iau2000_v1.tpc,target/kernels/gm_de431.tpc,target/kernels/moon_pa_de440_200625.bpc",
        ",".join(r["path"].replace(chr(92), "/") for r in fk),
    ]
    lines = iter(
        subprocess.check_output(
            cmd,
            cwd=ROOT,
            env=env,
            text=True,
            input="".join(q + "\n" for _, q, _ in rows),
        ).splitlines()
    )
    differences = []
    for family, q, reference in rows:
        actual = parse("gf", q, lines)
        if bits(reference) != bits(actual):
            differences.append([family, q, bits(reference), bits(actual)])
    if next(lines, None) is not None:
        raise ValueError("Unexpected extra result")
    report = dict(
        oracle=digest,
        native=args.native,
        platform=platform.platform(),
        binary=hashlib.sha256(exe.read_bytes()).hexdigest(),
        rows=len(rows),
        differences=differences,
    )
    out = ROOT / "target/strict-verification/finder-products.json"
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(report, indent=2))
    print(len(rows), "finder requests", len(differences), "differences")
    if differences or len(rows) != 1287:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
