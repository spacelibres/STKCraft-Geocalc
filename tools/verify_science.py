"""Compare native frame and Time output directly with CSPICE N0067."""

import argparse
import datetime
import json
import math
import os
import subprocess
from pathlib import Path

import spiceypy as s
from science_rpc import call

kernels = [
    "target/kernels/" + n
    for n in [
        "pck00011.tpc",
        "mars_iau2000_v1.tpc",
        "gm_de431.tpc",
        "moon_pa_de440_200625.bpc",
        "moon_de440_250416.tf",
        "moon_assoc_me.tf",
    ]
]
for p in kernels:
    s.furnsh(p)
cases = [
    (a, b, t)
    for frame in ["ECLIPJ2000", "IAU_EARTH", "IAU_MARS", "IAU_MOON", "MOON_ME"]
    for a, b in [("J2000", frame), (frame, "J2000")]
    for t in [-5e8, -1.0, 0.0, 1.0, 1e8, 403902000.0, 5e8]
]
parser = argparse.ArgumentParser()
parser.add_argument("--bin-dir", type=Path, default=Path("target/release"))
exe = parser.parse_args().bin_dir / (
    "wgc_geometry" + (".exe" if os.name == "nt" else "")
)
if s.tkvrsn("TOOLKIT") != "CSPICE_N0067":
    raise RuntimeError("Expected N0067")
data = subprocess.check_output(
    [str(exe), "frame_rep_epoch", ",".join(kernels[4:]), ",".join(kernels[:4])],
    env={**os.environ, "STKCRAFT_SPK": "target/kernels/de442.bsp"},
    text=True,
    input="".join(
        f"{a},{b},{t},MATRIX_ALL_ONE_ROW,ZYZ,NOT_INCLUDED,XYZ,rad,NONE,FRAME1,rad/s\n"
        for a, b, t in cases
    ),
)
diff = []
lines = data.splitlines()
for i, (a, b, t) in enumerate(cases):
    if not lines[2 * i].startswith("COLS,DATE"):
        raise RuntimeError(lines[2 * i])
    vals = list(map(float, lines[2 * i + 1].split(",")[1:]))
    for j, (v, x) in enumerate(
        zip(vals, [t, *s.pxform(a, b, t).flatten()], strict=True)
    ):
        if v.hex() != float(x).hex():
            diff.append((a, b, t, j, v.hex(), float(x).hex()))
if len(lines) != 140:
    raise ValueError(len(lines))
s.kclear()
s.furnsh("target/kernels/naif0012.tls")
s.furnsh("target/kernels/cassini/cas00172.tsc")
q = {
    "spacecraft_id": -82,
    "lsk_path": "target/kernels/naif0012.tls",
    "sclk_path": "target/kernels/cassini/cas00172.tsc",
    "native": True,
}
ticks = list(s.gdpool("SCLK01_COEFFICIENTS_82", 0, 10000)[::3])
cases = []
for tick in ticks:
    for t in (math.nextafter(tick, -math.inf), tick, math.nextafter(tick, math.inf)):
        if t >= 0:
            cases.append(("sclk_to_et", dict(q, ticks=t), {"et": s.sct2e(-82, t)}))
for t in [403902000.0, 403906000.0, 0.0] + [s.sct2e(-82, k) for k in ticks[1:]]:
    cases.append(
        (
            "et_to_sclk",
            dict(q, et=t),
            {"ticks": s.sce2c(-82, t), "clock_string": s.sce2s(-82, t)},
        )
    )
for date in [
    (1972, 6, 30),
    (1998, 12, 31),
    (2012, 6, 30),
    (2015, 6, 30),
    (2016, 12, 31),
]:
    for second in [59.0, 59.5, 60.0, 60.5, 60.999]:
        y, m, d = date
        cases.append(
            (
                "utc_to_et",
                dict(
                    lsk_path=q["lsk_path"],
                    year=y,
                    month=m,
                    day=d,
                    hour=23,
                    minute=59,
                    second=second,
                ),
                {"et": s.str2et(f"{y}-{m:02}-{d:02}T23:59:{second}")},
            )
        )
    day = datetime.date(y, m, d) + datetime.timedelta(days=1)
    cases.append(
        (
            "utc_to_et",
            dict(
                lsk_path=q["lsk_path"],
                year=day.year,
                month=day.month,
                day=day.day,
                hour=0,
                minute=0,
                second=0,
            ),
            {"et": s.str2et(day.isoformat() + "T00:00:00")},
        )
    )
if len(ticks) != 252 or len(cases) != 1039:
    raise ValueError("Incomplete clock sample")
rows = call(
    Path("web/native/target/release/stkcraft-web-time-mcp"),
    [(n, p) for n, p, r in cases],
)
for (name, params, expected), res in zip(cases, rows, strict=True):
    actual = json.loads(res["result"]["content"][0]["text"])
    for k, v in expected.items():
        if isinstance(v, str):
            if actual[k] != v:
                diff.append((name, k, params, v, actual[k]))
        elif float(actual[k]).hex() != float(v).hex():
            diff.append((name, k, params, float(v).hex(), float(actual[k]).hex()))
report = dict(matrices=len(lines) // 2, time_calls=len(rows), differences=diff)
out = Path("target/strict-verification/frame-time.json")
out.parent.mkdir(exist_ok=True)
out.write_text(json.dumps(report, indent=2))
print(report)
if diff:
    raise SystemExit(1)
