"""Fail on any row, error, interval or binary64 difference in the fixed matrix."""

import argparse
import hashlib
import json
import os
import platform
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "docs/science/boundary-n0067.json"


def bits(value):
    if isinstance(value, str):
        return value
    if isinstance(value, list):
        return [bits(v) for v in value]
    return float(value).hex()


def parse(mode, query, lines):
    line = next(lines)
    fields = line.split(",")
    if mode != "gf":
        if fields[0] == "ERROR":
            return line[6:]
        ids = query.split(",")
        if (
            fields[: len(ids) - 2] != ids[:-2]
            or float(fields[len(ids) - 2]).hex() != float(ids[-2]).hex()
            or fields[len(ids) - 1] != ids[-1]
        ):
            raise ValueError((line, query))
        return list(map(float, fields[len(ids) :]))
    ident = query.split(",")[0]
    if fields[:2] == ["ERROR", ident]:
        return line.split(",", 2)[2]
    if len(fields) != 3 or fields[:2] != ["BEGIN", ident]:
        raise ValueError(line)
    if not fields[2].isdigit():
        raise ValueError("Invalid window count")
    rows = []
    for j in range(int(fields[2])):
        row = next(lines).split(",")
        if len(row) != 6 or row[:3] != ["ROW", ident, str(j)]:
            raise ValueError(row)
        rows.append(list(map(float, row[3:])))
    if next(lines) != "END," + ident:
        raise ValueError(ident)
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin-dir", type=Path, default=Path("target/release"))
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    raw = FIXTURE.read_bytes()
    if (
        hashlib.sha256(raw).hexdigest()
        != "c6d11fdb79174a43eadf0b63c51ba8f5b16912cf1b5347d9243104fc8765a200"
    ):
        raise ValueError("Changed reference matrix")
    data = json.loads(raw)
    if {k: len(v) for k, v in data.items()} != {
        "state": 54,
        "phase": 45,
        "gf": 684,
        "coordinate": 63,
        "separation": 63,
        "subpoint": 63,
        "illumination": 63,
        "intercept": 63,
        "occultation": 9,
        "range_postprocessing": 9,
        "target_fov": 9,
        "ray_fov": 3,
    }:
        raise ValueError("Incomplete inventory")
    if args.native:
        from capture_boundary_matrix import capture

        if json.dumps(capture(), sort_keys=True) != json.dumps(data, sort_keys=True):
            raise ValueError("N0067 output changed")
    env = {k: v for k, v in os.environ.items() if not k.startswith("STKCRAFT_")}
    env["STKCRAFT_SPK"] = str(ROOT / "target/kernels/de442.bsp")
    report = dict(
        platform=platform.platform(),
        oracle=hashlib.sha256(raw).hexdigest(),
        native=args.native,
        differences=[],
        counts={},
        binaries={},
    )
    templates = json.loads(
        (ROOT / "docs/review-2026-11-11/gf-all-families/cases.json").read_bytes()
    )
    resources = {r["id"]: r["resources"] for r in templates if "resources" in r}
    fk = json.loads(
        (ROOT / "docs/review-2026-11-11/wgc-kernel-fk-provenance.json").read_bytes()
    )
    for family, rows in data.items():
        mode = family if family in ("state", "phase") else "gf"
        run_env = env.copy()
        binary = "wgc_gf" if mode == "gf" else "wgc_geometry"
        exe = args.bin_dir / (binary + (".exe" if os.name == "nt" else ""))
        report["binaries"][binary] = hashlib.sha256(exe.read_bytes()).hexdigest()
        cmd = [str(exe)] + ([] if mode == "gf" else [mode])
        if family in resources:
            r = resources[family]
            run_env.update(
                STKCRAFT_SPK=r["spk"],
                STKCRAFT_CK=r["ck"],
                STKCRAFT_LSK=r["lsk"],
                STKCRAFT_SCLK=r["sclk"],
            )
            cmd.extend(
                [r["pck"], r["fk"].replace(chr(92), "/"), r["ik"], str(r["instrument"])]
            )
        elif family not in ("gf", "state", "phase"):
            run_env["STKCRAFT_LSK"] = "target/kernels/naif0012.tls"
            cmd.extend(
                [
                    "target/kernels/pck00011.tpc,target/kernels/mars_iau2000_v1.tpc,target/kernels/gm_de431.tpc,target/kernels/moon_pa_de440_200625.bpc",
                    ",".join(r["path"].replace(chr(92), "/") for r in fk),
                ]
            )
        lines = iter(
            subprocess.check_output(
                cmd,
                input="".join(q + "\n" for q, _ in rows),
                text=True,
                env=run_env,
                cwd=ROOT,
            ).splitlines()
        )
        report["counts"][family] = len(rows)
        for query, reference in rows:
            actual = parse(mode, query, lines)
            if bits(actual) != bits(reference):
                report["differences"].append(
                    [family, query, bits(reference), bits(actual)]
                )
        if next(lines, None) is not None:
            raise ValueError("Unexpected extra result")
    out = ROOT / "target/strict-verification/boundaries.json"
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(report, indent=2))
    print(report["counts"], len(report["differences"]), "differences")
    if report["differences"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
