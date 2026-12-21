"""Recompute finder products from independent N0067 calls."""

import copy
import itertools
import json
import sys

import spiceypy as s
import wgc_gf_cases as g
from capture_boundary_matrix import CORRECTIONS, RELATIONS


def capture():
    cases = {x["id"]: x for x in g.cases()}
    rows = []

    def add(name, changes, rel=None):
        c = copy.deepcopy(cases[name])
        c["id"] = str(len(rows))
        p = c["payload"]
        p.update(changes)
        if rel:
            p["condition"]["relationalCondition"] = rel
        try:
            x = g.native_windows(c)
        except s.utils.exceptions.SpiceyError as e:
            x = e.short
        rows.append([name, g.local_parameters(c), x])

    for a, b, corr, rel in itertools.product(
        ["POINT", "SPHERE"], ["POINT", "SPHERE"], CORRECTIONS, RELATIONS
    ):
        add("separation", dict(shape1=a, shape2=b, aberrationCorrection=corr), rel)
    for mode, corr in itertools.product(
        ["ANY", "FULL", "PARTIAL", "ANNULAR"], CORRECTIONS
    ):
        add("occultation", dict(occultationType=mode, aberrationCorrection=corr))
    for name in ["separation", "distance", "range_rate"]:
        for corr in CORRECTIONS:
            for a, b, c in [
                (301, 301, 399),
                (301, 10, 301),
                (301, 10, 10),
                (301, 301, 301),
            ]:
                if name in ["distance", "range_rate"] and (a != c or b != 10):
                    continue
                p = dict(observer=str(c), aberrationCorrection=corr)
                if name == "separation":
                    p.update(target1=str(a), target2=str(b))
                else:
                    p.update(target=str(a))
                for rel in RELATIONS:
                    add(name, p, rel)
    for corr, angle, rel in itertools.product(
        CORRECTIONS, ["INCIDENCE", "EMISSION", "PHASE"], RELATIONS
    ):
        add(
            "illumination",
            dict(
                aberrationCorrection=corr,
                condition=dict(
                    angleType=angle, relationalCondition=rel, referenceValue=90.0
                ),
            ),
        )
    for corr, complement, adj, filtering, units in itertools.product(
        CORRECTIONS,
        [False, True],
        ["NO_ADJUSTMENT", "EXPAND_INTERVALS", "CONTRACT_INTERVALS"],
        ["NO_FILTERING", "FILTER_INTERVALS"],
        ["SECONDS", "MINUTES", "HOURS", "DAYS"],
    ):
        add(
            "range_postprocessing",
            dict(
                aberrationCorrection=corr,
                shouldComplementWindow=complement,
                intervalAdjustment=adj,
                intervalFiltering=filtering,
                outputDurationUnits=units,
            ),
        )
    s.kclear()
    return rows


if __name__ == "__main__":
    sys.stdout.buffer.write(
        (json.dumps(capture(), separators=(",", ":"), allow_nan=False) + "\n").encode()
    )
