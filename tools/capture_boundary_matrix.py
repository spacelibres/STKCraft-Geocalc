"""Generate an independent N0067 oracle for the bounded search and edge matrix."""

import itertools
import json
import math
import sys
from copy import deepcopy

import spiceypy as s
import wgc_gf_cases as gf
from verify_state_sweep import CORRECTIONS, ROOT, digest

SPK = ROOT / "target/kernels/de442.bsp"
RELATIONS = "< > = LOCMIN LOCMAX ABSMIN ABSMAX".split()
BODIES = [
    (301, 10, 399),
    (301, 301, 399),
    (301, 10, 301),
    (301, 10, 10),
    (301, 301, 301),
]


def expected(fn, *args):
    try:
        return fn(*args)
    except s.utils.exceptions.SpiceyError as exc:
        return exc.short


def state(et, corr):
    v, lt = s.spkez(301, et, "J2000", corr, 399)
    target_et = et if corr == "NONE" else et + lt if corr.startswith("X") else et - lt
    return [*v, lt, s.vnorm(v[:3]), s.vnorm(v[3:]), target_et]


def phase(a, b, c, corr):
    angle = s.phaseq(0.0, str(a), str(b), str(c), corr)
    return [angle, angle * s.dpr()]


def capture():
    baseline = json.loads((ROOT / "docs/science/baseline.json").read_bytes())[
        "native_sweep"
    ]
    if (
        digest(SPK) != baseline["kernel"]
        or s.tkvrsn("TOOLKIT") != baseline["version"]
        or s.__version__ != baseline["spiceypy"]
    ):
        raise ValueError("Oracle profile changed")
    s.kclear()
    s.furnsh(str(SPK))
    s.gfstol(1e-6)
    data = {"state": [], "phase": [], "gf": []}
    for edge, corr, direction in itertools.product(
        s.spkcov(str(SPK), 301)[:], CORRECTIONS, [-math.inf, None, math.inf]
    ):
        et = edge if direction is None else math.nextafter(edge, direction)
        data["state"].append([f"301,399,{et},{corr}", expected(state, et, corr)])
    for (a, b, c), corr in itertools.product(BODIES, CORRECTIONS):
        data["phase"].append([f"{a},{b},{c},0,{corr}", expected(phase, a, b, c, corr)])

    def add(kind, ref, corr, rel, cf, step, bodies=BODIES[0]):
        a, b, c = bodies
        p = gf.payload(
            "GF_" + kind + "_SEARCH",
            cf,
            step,
            target=str(a),
            observer=str(c),
            illuminator=str(b),
            aberrationCorrection=corr,
            condition=dict(relationalCondition=rel, referenceValue=ref),
        )
        case = dict(id=str(len(data["gf"])), payload=p)
        data["gf"].append(
            [gf.local_parameters(case), expected(gf.native_windows, case)]
        )

    for args in itertools.product(
        [("DISTANCE", 400000.0), ("RANGE_RATE", 0.0), ("PHASE_ANGLE", 90.0)],
        CORRECTIONS,
        RELATIONS,
        [
            ([(0.0, 2592000.0)], 3600.0),
            ([(-86400.0, -1.0), (1.0, 86400.0)], 7200.0),
            ([(0.0, 0.0)], 1.0),
        ],
    ):
        (kind, ref), corr, rel, (cf, step) = args
        add(kind, ref, corr, rel, cf, step)
    for bodies, corr in itertools.product(BODIES[1:], CORRECTIONS):
        add("PHASE_ANGLE", 90.0, corr, ">", [(0.0, 86400.0)], 3600.0, bodies)
    for corr in CORRECTIONS:
        distance = s.vnorm(s.spkpos("301", 0.0, "J2000", corr, "399")[0])
        for value, rel in itertools.product(
            [
                math.nextafter(distance, -math.inf),
                distance,
                math.nextafter(distance, math.inf),
            ],
            ["<", "=", ">"],
        ):
            add("DISTANCE", value, corr, rel, [(0.0, 86400.0)], 3600.0)
    gf.load()
    cases = json.loads(
        (ROOT / "docs/review-2026-11-11/gf-all-families/cases.json").read_bytes()
    )
    for template in cases:
        name = template["id"]
        if name in ("distance", "phase", "range_rate"):
            continue
        if "resources" in template:
            s.kclear()
            for filename in (
                "pck00010.tpc",
                "enceladus_ssd_250728_v2.tpc",
                "cas_v44.tf",
                "cas_iss_v10.ti",
                "cas00172.tsc",
                "200128RU_SCPSE_12280_12328.bsp",
                "12289_12294ra.bc",
            ):
                s.furnsh(str(ROOT / "target/kernels/cassini" / filename))
            s.furnsh(str(ROOT / "target/kernels/naif0012.tls"))
            s.furnsh(str(SPK))
        corrections = ["NONE", "S", "XS"] if name == "ray_fov" else CORRECTIONS
        relations = (
            RELATIONS
            if "condition" in template["payload"] and name != "range_postprocessing"
            else [None]
        )
        rows = data[name] = []
        for corr, rel in itertools.product(corrections, relations):
            event = deepcopy(template)
            event["id"] = str(len(rows))
            payload = event["payload"]
            payload["aberrationCorrection"] = corr
            if rel:
                payload["condition"]["relationalCondition"] = rel
            rows.append(
                [gf.local_parameters(event), expected(gf.native_windows, event)]
            )
    s.kclear()
    return data


if __name__ == "__main__":
    raw = json.dumps(capture(), separators=(",", ":"), allow_nan=False)
    sys.stdout.buffer.write(raw.encode("utf-8") + b"\n")
