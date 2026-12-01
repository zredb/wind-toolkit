#!/usr/bin/env python3
"""Verify bundled WRG fixture byte hashes and declared grid record counts."""
from __future__ import annotations
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MANIFEST = ROOT / "docs" / "sample-data-manifest.json"


def main() -> int:
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    failed = False
    for item in manifest["samples"]:
        path = ROOT / item["path"]
        if not path.is_file():
            print(f"MISSING: {item['path']}")
            failed = True
            continue
        raw = path.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        lines = raw.decode("utf-8", errors="strict").splitlines()
        header = lines[0].split()
        count = sum(bool(line.strip()) for line in lines[1:])
        expected = item["grid_dimensions_as_declared"][0] * item["grid_dimensions_as_declared"][1]
        checks = {
            "sha256": digest == item["sha256"],
            "bytes": len(raw) == item["bytes"],
            "header": header == item["header_tokens"],
            "record_count": count == item["grid_point_records"] == expected,
        }
        print(f"{item['path']}: " + ", ".join(f"{k}={'OK' if v else 'FAIL'}" for k, v in checks.items()))
        failed |= not all(checks.values())
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
