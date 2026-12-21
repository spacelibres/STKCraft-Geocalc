"""Check inverse sine rounding using the sine of binary64 midpoints."""

import math
import random
import struct
import sys
from decimal import Decimal as D
from decimal import localcontext


def sine(x):
    term = total = x
    for k in range(2, 90, 2):
        term *= -x * x / (k * (k + 1))
        total += term
    return total


def rounded(x):
    if x == 0:
        return x
    with localcontext() as ctx:
        ctx.prec = 110
        value = D(x)
        if x < 2**-27:
            return x
        y = math.asin(x)
        for _ in range(5):
            low, high = math.nextafter(y, -math.inf), math.nextafter(y, math.inf)
            left = sine((D(low) + D(y)) / 2)
            right = sine((D(high) + D(y)) / 2)
            if min(abs(value - left), abs(value - right)) < D("1e-90"):
                raise ValueError("Indeterminate rounding")
            if left < value < right:
                return y
            y = low if value < left else high
    raise ValueError("Missing bracket")


def rows():
    rng = random.Random(301399)
    samples = [-0.0, 0.0, math.ulp(0.0)]
    for v in [
        2**-27,
        0.125,
        0.25,
        0.5,
        float.fromhex("0x1.1e811d9e42dbep-1"),
        math.sqrt(0.5),
    ]:
        samples.extend([math.nextafter(v, 0.0), v, math.nextafter(v, 1.0)])
    samples.extend(rng.random() * math.sqrt(0.5) for _ in range(1024))
    for x in samples:
        yield struct.pack(">dd", x, rounded(x)).hex()


if __name__ == "__main__":
    sys.stdout.buffer.write(("\n".join(rows()) + "\n").encode())
