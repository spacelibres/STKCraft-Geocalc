"""Verify pinned visual assets and the public engine version."""
import hashlib
import json
from pathlib import Path
import tomllib
import unittest

ROOT=Path(__file__).resolve().parents[2]
class PresentationAssets(unittest.TestCase):
    def test_official_vi_masters_match_the_pinned_source(self):
        directory=ROOT/'web/public/brand'
        provenance=json.loads((directory/'provenance.json').read_text())
        self.assertEqual(provenance['source'],'https://github.com/spacelibres/vi')
        for name,expected in provenance['files'].items():
            self.assertEqual(hashlib.sha256((directory/name).read_bytes()).hexdigest(),expected,name)
    def test_engine_label_tracks_the_crate(self):
        version=tomllib.loads((ROOT/'Cargo.toml').read_text())['package']['version']
        self.assertEqual(json.loads((ROOT/'web/lib/release.json').read_text())['version'],version)
