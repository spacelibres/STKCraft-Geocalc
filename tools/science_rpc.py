"""Strict JSON-lines MCP client for native acceptance checks."""

import json
import os
import subprocess
from pathlib import Path


def call(binary, calls):
    msgs = [
        dict(
            id=1,
            method="initialize",
            params=dict(
                protocolVersion="2025-11-25",
                capabilities={},
                clientInfo=dict(name="check", version="1"),
            ),
        ),
        dict(method="notifications/initialized"),
    ]
    for i, (name, args) in enumerate(calls, 2):
        msgs.append(
            dict(id=i, method="tools/call", params=dict(name=name, arguments=args))
        )
    exe = Path(str(binary) + (".exe" if os.name == "nt" else ""))
    data = subprocess.check_output(
        [str(exe)],
        input="".join(json.dumps(dict(jsonrpc="2.0", **m)) + "\n" for m in msgs),
        encoding="utf-8",
    )
    rows = [json.loads(line) for line in data.splitlines()]
    if [r["id"] for r in rows] != list(range(1, len(calls) + 2)):
        raise ValueError("Missing, extra or unordered MCP responses")
    for row in rows:
        if "error" in row or row["result"].get("isError"):
            raise ValueError(row)
    return rows[1:]
