"""Generate fresh N0067 controls without modifying source kernels."""

import hashlib
import itertools
import json
import math
import sys
from pathlib import Path

import spiceypy as s

ROOT = Path(__file__).resolve().parents[1]
G = ROOT / "tests/golden"


def adjacent(x):
    return math.nextafter(x, -math.inf), x, math.nextafter(x, math.inf)


def rows():
    if s.tkvrsn("TOOLKIT") != "CSPICE_N0067":
        raise ValueError("Requires N0067")
    meta = json.loads(
        (ROOT / "docs/reference/native-cross-platform/metadata.json").read_bytes()
    )
    library = Path(s.utils.libspicehelper.libspice._name)
    if (
        hashlib.sha256(library.read_bytes()).hexdigest()
        != meta["windows_library_sha256"]
    ):
        raise ValueError("Unexpected Windows CSPICE")
    s.kclear()
    for name in ("optimized", "unoptimized"):
        h = s.dasopr(str(G / "dsk" / (name + ".bds")))
        seg, found = s.dlabfs(h)
        for i in range(2):
            if not found:
                raise ValueError("Missing DSK segment")
            vertices = s.dskv02(h, seg, 1, 6)
            plates = s.dskp02(h, seg, 1, 8)
            edges = sorted(
                {
                    tuple(sorted((a - 1, b - 1)))
                    for p in plates
                    for a, b in itertools.combinations(p, 2)
                }
            )
            aims = [*vertices, *[(vertices[a] + vertices[b]) / 2 for a, b in edges]]
            for aim, axis in itertools.product(aims, range(3)):
                origin = [0.0, 0.0, 0.0]
                origin[axis] = 20.0
                direction = list(map(float, aim - origin))
                j = (axis + 1) % 3
                for v in adjacent(direction[j]):
                    ray = direction.copy()
                    ray[j] = v
                    try:
                        plate, point, found = s.dskx02(h, seg, origin, ray)
                        result = (
                            [plate, *point, *s.dskn02(h, seg, plate)] if found else []
                        )
                    except s.utils.exceptions.NotFoundError:
                        result = []
                    yield ["dsk", name, i, *origin, *ray, *result]
            for axis in range(3):
                for sign in [-1.0, 1.0]:
                    origin = [20.0, 20.0, 20.0]
                    ray = [0.0, 0.0, 0.0]
                    ray[axis] = sign
                    plate, point, found = s.dskx02(h, seg, origin, ray)
                    if found:
                        raise ValueError("Expected exterior miss")
                    yield ["dsk", name, i, *origin, *ray]
            if not i:
                seg, found = s.dlafns(h, seg)
        s.dascls(h)
    s.furnsh(str(ROOT / "target/kernels/pck00011.tpc"))
    s.furnsh(str(G / "dynamic_euler.tf"))
    for n in [*range(12), *range(156, 168), *range(312, 324)]:
        name = "DYN_EULER_" + str(n)
        for origin, (a, b), mode in itertools.product(
            [123.456, 345.678], [(name, "J2000"), ("J2000", name)], ["px", "sx"]
        ):
            for et in adjacent(origin):
                matrix = s.pxform(a, b, et) if mode == "px" else s.sxform(a, b, et)
                yield [mode, a, b, et, *matrix.flatten()]
    s.kclear()
    for name, inst in [
        ("ck_types_a", -100011),
        ("ck_types_a", -200011),
        ("ck_types_a", -300011),
        ("ck4", -740000),
        ("ck5", -750000),
        ("ck6", -760000),
        ("cassini", -82000),
    ]:
        path = str(
            ROOT / "target/kernels/cassini/12289_12294ra.bc"
            if name == "cassini"
            else G / (name + ".bc")
        )
        s.furnsh(path)
        bounds = list(s.ckcov(path, inst, False, "INTERVAL", 0.0, "SCLK"))
        for x in sorted(set(bounds[:6] + bounds[-4:])):
            for tick, av, tol in itertools.product(
                adjacent(x), [0, 1], [0.0, math.ulp(x)]
            ):
                try:
                    if av:
                        m, w, t, found = s.ckgpav(inst, tick, tol, "J2000")
                    else:
                        m, t, found = s.ckgp(inst, tick, tol, "J2000")
                        w = []
                    result = [t, *m.flatten(), *w] if found else []
                except s.utils.exceptions.NotFoundError:
                    result = []
                yield ["ck", name, inst, tick, tol, av, *result]
        s.kclear()


def capture():
    with s.no_found_check():
        return "".join(
            ",".join(str(x) if isinstance(x, str) else repr(float(x)) for x in row)
            + "\n"
            for row in rows()
        )


if __name__ == "__main__":
    sys.stdout.buffer.write(capture().encode())
