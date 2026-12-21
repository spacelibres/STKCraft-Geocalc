"""Re-evaluate every DSK, frame and CK request using an independent Linux N0067 library."""

import ctypes as c
import hashlib
import json
import sys
from pathlib import Path


def capture(lib):
    base = Path("tests/golden")
    meta = json.loads(
        Path("docs/reference/native-cross-platform/metadata.json").read_bytes()
    )
    if hashlib.sha256(lib.read_bytes()).hexdigest() != meta["linux_library_sha256"]:
        raise ValueError("Unexpected Linux CSPICE")
    api = c.CDLL(str(lib.resolve()))
    api.tkvrsn_c.restype = c.c_char_p
    if api.tkvrsn_c(b"TOOLKIT") != b"CSPICE_N0067":
        raise ValueError("Unexpected toolkit")
    api.erract_c(b"SET", 0, b"RETURN")
    api.furnsh_c(b"target/kernels/pck00011.tpc")
    api.furnsh_c(b"tests/golden/dynamic_euler.tf")
    D = c.c_double
    loaded = None
    for i, line in enumerate((base / "spatial_edges.csv").read_text().splitlines()):
        row = line.split(",")
        if row[0] == "dsk":
            handle, found, plate = c.c_int(), c.c_int(), c.c_int()
            seg = (c.c_int * 8)()
            api.dasopr_c(
                str(base / "dsk" / (row[1] + ".bds")).encode(), c.byref(handle)
            )
            api.dlabfs_c(handle, seg, c.byref(found))
            for _ in range(int(float(row[2]))):
                if not found.value:
                    raise ValueError(i)
                nxt = (c.c_int * 8)()
                api.dlafns_c(handle, seg, nxt, c.byref(found))
                seg = nxt
            if not found.value:
                raise ValueError(i)
            vector = D * 3
            origin = vector(*map(float, row[3:6]))
            direction = vector(*map(float, row[6:9]))
            point, normal = vector(), vector()
            api.dskx02_c(
                handle, seg, origin, direction, c.byref(plate), point, c.byref(found)
            )
            values = []
            if found.value:
                api.dskn02_c(handle, seg, plate, normal)
                values = [float(plate.value), *point, *normal]
            api.dascls_c(handle)
            offset = 9
        elif row[0] == "ck":
            name = row[1]
            if loaded != name:
                api.kclear_c()
                path = (
                    "target/kernels/cassini/12289_12294ra.bc"
                    if name == "cassini"
                    else "tests/golden/" + name + ".bc"
                )
                api.furnsh_c(path.encode())
                loaded = name
            m = (D * 9)()
            w = (D * 3)()
            t = D()
            found = c.c_int()
            args = [int(float(row[2])), D(float(row[3])), D(float(row[4])), b"J2000", m]
            av = int(float(row[5]))
            if av:
                api.ckgpav_c(*args, w, c.byref(t), c.byref(found))
            else:
                api.ckgp_c(*args, c.byref(t), c.byref(found))
            values = [t.value, *m, *(w if av else [])] if found.value else []
            offset = 6
        else:
            px = row[0] == "px"
            m = (D * (9 if px else 36))()
            fn = api.pxform_c if px else api.sxform_c
            fn(row[1].encode(), row[2].encode(), D(float(row[3])), m)
            values = list(m)
            offset = 4
        if api.failed_c():
            raise RuntimeError(i)
        if [x.hex() for x in values] != [float(x).hex() for x in row[offset:]]:
            yield ",".join([str(i), *map(repr, values)])


if __name__ == "__main__":
    sys.stdout.buffer.write(("\n".join(capture(Path(sys.argv[1]))) + "\n").encode())
