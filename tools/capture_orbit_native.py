"""Trace the specific Moon OSCELT/VSEP positive-dot branch in native CSPICE."""

import ctypes as c
import hashlib
import json
import math
from pathlib import Path
import sys

lib = Path(sys.argv[1]).resolve()
s = c.CDLL(str(lib))
D = c.c_double
V = D * 3
for name in ("vnorm_c", "vdot_c", "vsep_c", "dpr_c"):
    getattr(s, name).restype = D
s.tkvrsn_c.restype = c.c_char_p
inputs = {}
for name in ("de442.bsp", "gm_de431.tpc"):
    path = Path("target/kernels") / name
    with path.open("rb") as stream:
        inputs[name] = hashlib.file_digest(stream, "sha256").hexdigest()
    s.furnsh_c(str(path).encode())
state, gm, elements = (D * 6)(), D(), (D * 8)()
s.spkez_c(301, D(0), b"J2000", b"NONE", 399, state, c.byref(D()))
s.bodvrd_c(b"EARTH", b"GM", 1, c.byref(c.c_int()), c.byref(gm))
s.oscelt_c(state, D(0), gm, elements)
r, v = V(*state[:3]), V(*state[3:])
h, e, a, b, delta = V(), V(), V(), V(), V()
s.vcrss_c(r, v, h)
node = V(-h[1], h[0], 0)
factor = s.vnorm_c(v) * s.vnorm_c(v) - gm.value / s.vnorm_c(r)
s.vlcom_c(D(factor), r, D(-s.vdot_c(r, v)), v, e)
s.vscl_c(D(1 / gm.value), e, e)
s.unorm_c(node, a, c.byref(D()))
s.unorm_c(e, b, c.byref(D()))
s.vsub_c(a, b, delta)
x = s.vnorm_c(delta) * 0.5
angle = s.vsep_c(node, e)
if s.failed_c() or s.vdot_c(a, b) <= 0 or e[2] < 0 or angle != elements[4]:
    raise RuntimeError("Trace does not reproduce OSCELT")


def bits(v):
    return [i.hex() for i in v]


print(
    json.dumps(
        dict(
            toolkit=s.tkvrsn_c(b"TOOLKIT").decode(),
            library=hashlib.sha256(lib.read_bytes()).hexdigest(),
            kernels=inputs,
            state=bits(state),
            gm=gm.value.hex(),
            node=bits(node),
            eccentricity=bits(e),
            unit_node=bits(a),
            unit_eccentricity=bits(b),
            argument=x.hex(),
            host_asin=math.asin(x).hex(),
            vsep=angle.hex(),
            oscelt=elements[4].hex(),
            dpr=s.dpr_c().hex(),
            degrees=angle * s.dpr_c(),
        ),
        indent=2,
    )
)
