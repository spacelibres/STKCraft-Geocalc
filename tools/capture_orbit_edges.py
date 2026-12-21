"""Recompute synthetic Cartesian orbit limits using CSPICE N0067 only."""

import itertools
import math
import sys

import spiceypy as spice


def rows():
    if spice.tkvrsn("TOOLKIT") != "CSPICE_N0067":
        raise RuntimeError("N0067 required")
    for radius, radial, transverse, normal, gm in itertools.product(
        (0.0, 1.0),
        (-1.0, 0.0, 1.0),
        (
            0.0,
            -1.0,
            math.nextafter(1.0, 0.0),
            1.0,
            math.nextafter(1.0, 2.0),
            math.sqrt(2.0),
            2.0,
        ),
        (0.0, 1.0e-12, 1.0e-9),
        (-1.0, 0.0, 1.0),
    ):
        state = [radius, 0.0, 0.0, radial, transverse, normal]
        try:
            el = spice.oscltx(state, 0.0, gm)
            result = [
                *el[:6],
                *el[8:11],
                spice.vnorm(state[:3]),
                spice.vnorm(state[3:]),
                gm,
            ]
        except spice.utils.exceptions.SpiceyError as exc:
            result = [exc.short]
        yield ",".join(map(str, [*state, gm, *result]))


if __name__ == "__main__":
    sys.stdout.buffer.write(("\n".join(rows()) + "\n").encode("ascii"))
