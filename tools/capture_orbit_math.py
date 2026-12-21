"""Independent high-precision arithmetic for orbital scalar checks."""

import math
import random
import struct
import sys
from decimal import Decimal as D
from decimal import localcontext
from itertools import product


def atan(x):
    if x > 1:
        return PI / 2 - atan(1 / x)
    if x > D("0.5"):
        return PI / 4 - atan((1 - x) / (1 + x))
    term = value = x
    for n in range(1, 200):
        term *= -x * x
        value += term / (2 * n + 1)
    return value


PI = D(
    "3.14159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534211706798214808651"
)


def angle(y, x):
    if not y:
        return math.copysign(math.pi if math.copysign(1.0, x) < 0 else 0.0, y)
    if not x:
        return math.copysign(math.pi / 2, y)
    a = atan(abs(D(y) / D(x)))
    return math.copysign(float(PI - a if x < 0 else a), y)


def cases():
    rng = random.Random(20261221)

    def near(x):
        return [math.nextafter(x, -math.inf), x, math.nextafter(x, math.inf)]

    for x, y in product(
        [0.0, -0.0, 1.0, -1.0, 2.0**-1022, 2.0**1023],
        [0.0, -0.0, 1.0, -1.0, math.ulp(0.0), *near(0.5), *near(2.0**-28)],
    ):
        yield "atan2", y, x, angle(y, x)
    for x, y in [(136843.44121533085, 29677.708480149027)] + [
        (rng.uniform(-1, 1), rng.uniform(-1, 1)) for _ in range(512)
    ]:
        yield "atan2", y, x, angle(y, x)
    for x, k in product(
        [
            2.0**-100,
            *near(1.0),
            *near(2.0),
            *near(398600.4354360959),
            *near(1.0e10),
            2.0**200,
        ],
        [1.0 / 3.0, 2.0 / 3.0, 1.5],
    ):
        yield "pow", x, k, float(D(x) ** D(k))
    for x in [
        *(1.0 + i * 2.0**-53 for i in range(-16, 1)),
        *(1.0 + i * 2.0**-52 for i in range(1, 17)),
        *near(1.0 - 2.0**-28),
        *near(1.0 + 2.0**-28),
    ]:
        yield "pow", x, 1.5, float(D(x) ** D("1.5"))
    for x in [*near(1.0), *near(2.0), *near(10.0), *near(100.0), *near(700.0)]:
        yield "log", x, 0.0, float(D(x).ln())
        for v in [-x, x]:
            yield "sinh", v, 0.0, float((D(v).exp() - D(-v).exp()) / 2)


def capture():
    with localcontext() as ctx:
        ctx.prec = 110
        return "".join(
            name + "," + struct.pack(">ddd", a, b, value).hex() + "\n"
            for name, a, b, value in cases()
        )


if __name__ == "__main__":
    sys.stdout.buffer.write(capture().encode())
