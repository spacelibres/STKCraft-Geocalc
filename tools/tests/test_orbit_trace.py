"""Check the native VSEP branch without using a platform-specific tolerance."""

import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2] / "docs/reference/native-cross-platform"


class OrbitTrace(unittest.TestCase):
    def test_common_argument(self):
        meta = json.loads((ROOT / "metadata.json").read_bytes())
        common = []
        results = []
        for host in ("windows", "linux"):
            row = json.loads((ROOT / f"orbit-{host}.json").read_bytes())
            self.assertEqual(row.pop("library"), meta[host + "_library_sha256"])
            self.assertEqual(row["toolkit"], meta["cspice"])
            for kernel in ("de442.bsp", "gm_de431.tpc"):
                self.assertEqual(row["kernels"][kernel], meta["kernels"][kernel])
            self.assertEqual(row["argument"], "0x1.1e811d9e42dbep-1")
            half = float.fromhex(row.pop("host_asin"))
            results.append(half)
            for field in ("vsep", "oscelt"):
                self.assertEqual((2 * half).hex(), row.pop(field))
            self.assertEqual(2 * half * float.fromhex(row["dpr"]), row.pop("degrees"))
            common.append(row)
        self.assertEqual(*common)
        import math

        self.assertEqual(math.nextafter(results[0], results[1]), results[1])
        self.assertNotEqual(*results)
