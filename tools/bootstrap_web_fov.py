"""Install the seven pinned Cassini kernels used by the web FOV examples."""

import json
from pathlib import Path

from bootstrap_reference import ROOT, ensure_download, pinned_kernel_records

REQUIRED = {
    "cassini/12289_12294ra.bc",
    "cassini/200128RU_SCPSE_12280_12328.bsp",
    "cassini/cas00172.tsc",
    "cassini/cas_iss_v10.ti",
    "cassini/cas_v44.tf",
    "cassini/enceladus_ssd_250728_v2.tpc",
    "cassini/pck00010.tpc",
}


def prepare(directory: Path, verify_only=False):
    manifest = json.loads((ROOT / "docs/reference/CSPICE_N0067.json").read_bytes())
    records = pinned_kernel_records(manifest)
    selected = {r["name"]: r for r in records if r["name"] in REQUIRED}
    if selected.keys() != REQUIRED:
        raise ValueError("Incomplete pinned Cassini web inventory")
    for name, record in selected.items():
        ensure_download(directory / name, record["url"], record["sha256"], verify_only)
    print("Verified seven Cassini web kernels against the pinned NAIF records.")


if __name__ == "__main__":
    prepare(ROOT / "target/kernels")
