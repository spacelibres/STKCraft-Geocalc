"""Reject incomplete or corrupted offline web kernel sets."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bootstrap_web_fov as fov


class WebFov(unittest.TestCase):
    def test_incomplete_inventory(self):
        with patch.object(fov, "pinned_kernel_records", return_value=[]):
            with self.assertRaisesRegex(ValueError, "Incomplete"):
                fov.prepare(Path("unused"), verify_only=True)

    def test_damaged_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            first = Path(tmp) / sorted(fov.REQUIRED)[0]
            first.parent.mkdir()
            first.write_bytes(b"truncated")
            with self.assertRaisesRegex(RuntimeError, "Missing or changed"):
                fov.prepare(Path(tmp), verify_only=True)

    def test_default_context(self):
        with patch.object(fov, "ensure_download") as download:
            fov.prepare(Path("target/kernels"))
            self.assertEqual(download.call_count, 7)
            self.assertEqual(
                {args.args[0] for args in download.call_args_list},
                {Path("target/kernels") / name for name in fov.REQUIRED},
            )
