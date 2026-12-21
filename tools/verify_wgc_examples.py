"""Run the native MCP server against the 24 retained WGC2 web examples."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import sys
from science_rpc import call

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "web/nasa"))
import compare as c


def context(fov):
    base = "target/kernels/"

    def paths(names):
        return [base + n for n in names.split()]

    kernels = dict(
        spk=paths("de442.bsp"),
        pck=paths(
            "pck00011.tpc mars_iau2000_v1.tpc gm_de431.tpc moon_pa_de440_200625.bpc"
        ),
        fk=paths("moon_de440_250416.tf moon_assoc_me.tf"),
        lsk=base + "naif0012.tls",
    )
    if fov:
        d = base + "cassini/"
        kernels["spk"].insert(0, d + "200128RU_SCPSE_12280_12328.bsp")
        kernels["fk"].append(d + "cas_v44.tf")
        kernels.update(
            pck=[d + "pck00010.tpc", d + "enceladus_ssd_250728_v2.tpc"],
            ik=d + "cas_iss_v10.ti",
            instrument_id=-82360,
            ck=[d + "12289_12294ra.bc"],
            sclk=[dict(spacecraft_id=-82, path=d + "cas00172.tsc")],
        )
    return kernels


def encode(value):
    try:
        return float(value).hex()
    except ValueError:
        return value


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin-dir", type=Path, default=Path("target/release"))
    parser.add_argument("--portable", action="store_true")
    args = parser.parse_args()
    binary = args.bin_dir / "stkcraft-geocalc-mcp"
    if args.portable:
        import subprocess

        os.environ.update(
            STKCRAFT_ORBIT_ASIN="portable",
            STKCRAFT_ORBIT_MATH="portable",
            STKCRAFT_CK_MATH="portable",
            STKCRAFT_FRAME_MATH="portable",
            STKCRAFT_WGC_GLIBC_ROT3="1",
        )
        geometry = args.bin_dir / (
            "wgc_geometry.exe" if os.name == "nt" else "wgc_geometry"
        )
        for flag, expected in [
            ("--rotation-profile", "glibc-fma-r3"),
            ("--orbit-asin-profile", "portable"),
            ("--orbit-math-profile", "portable"),
            ("--ck-math-profile", "portable"),
            ("--frame-math-profile", "portable"),
        ]:
            if (
                subprocess.check_output([str(geometry), flag], text=True).strip()
                != expected
            ):
                raise ValueError("Portable math selection failed for " + flag)
    captures = ROOT / "docs/reference/wgc-live-24"
    hashes = dict(
        line.split()[::-1]
        for line in (captures / "SHA256SUMS.txt").read_text().splitlines()
    )
    calls = []
    tables = {}
    for e in json.loads((ROOT / "web/lib/examples.json").read_bytes())[:24]:
        op = e["operation"]
        path = captures / (op + ".jsonl")
        if hashlib.sha256(path.read_bytes()).hexdigest() != hashes.pop(path.name):
            raise ValueError(op)
        p = e["parameters"].copy()
        if op in c.FINDERS:
            p["confinement"] = [e["window"]]
        else:
            p["epoch_et"] = e["epoch"]
        kernels = context(
            op in ("gf_target_in_instrument_fov_search", "gf_ray_in_fov_search")
        )
        request = c.payload_for(op, p, [1], kernels.get("instrument_id"))
        tables[op] = c.wgc.Wgc(False, 25, replay=path).run(request)
        calls.append((op, dict(p, kernels=kernels)))
    if hashes or len(tables) != 24 or len(set(tables) & c.FINDERS) != 11:
        raise ValueError("Expected 13 calculators and 11 finders")
    os.environ["STKCRAFT_WEB_FULL_OUTPUT"] = "1"
    report = {}
    for (op, p), row in zip(calls, call(binary, calls), strict=True):
        local = row["result"]["structuredContent"]
        remote = tables[op]
        for bad in (
            dict(remote, columns=remote["columns"][::-1]),
            dict(remote, rows=[]),
            dict(
                remote,
                columns=[dict(remote["columns"][0], units="invalid")]
                + remote["columns"][1:],
            ),
        ):
            if c.compare(op, local, bad, p)["status"] in (
                "display_match",
                "empty_match",
            ):
                raise ValueError("Damaged table accepted for " + op)
        report[op] = c.compare(op, local, remote, p)
        print(op, report[op]["status"], len(report[op]["cells"]))
    filename = "portable-24.json" if args.portable else "contract-24.json"
    out = ROOT / "target/strict-verification" / filename
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(report, indent=2))
    if args.portable:
        expected = json.loads((ROOT / "docs/science/portable-24.json").read_bytes())
        actual = {
            op: [[c["row"], c["field"], encode(c["local"])] for c in r["cells"]]
            for op, r in report.items()
        }
        if actual != expected:
            raise ValueError("Portable raw fields differ from the Linux 0.2.9 control")
    if (
        any(
            r["status"] != "display_match" or not r["cells"] or r["unmapped"]
            for r in report.values()
        )
        or sum(len(r["cells"]) for r in report.values()) != 143
    ):
        raise SystemExit("WGC display contract failed")


if __name__ == "__main__":
    main()
