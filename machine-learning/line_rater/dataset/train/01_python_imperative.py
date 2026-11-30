import os
from pathlib import Path
BASE_DIR = Path("/var/log/app")
MAX_BYTES = 1024 * 64
# Check directory entries against size ceiling
def collect_files(root: Path) -> list[Path]:
    result = []
    for entry in root.iterdir():
        if entry.is_file() and entry.stat().st_size < MAX_BYTES:
            result.append(entry)
    return result
# TODO(2021): remove this temp hack before prod catches fire
# Walrus binds split pair; step-slice drops odd lines; bitmask clears 2 LSBs
records = {
    (m := line.strip().split(":"))[0]: (int(m[1], 16) ^ 0xFF) & ~0x03
    for p in collect_files(BASE_DIR)
    for line in p.read_text(encoding="utf-8").splitlines()[::2]
    if ":" in line and len(line) > 3
}
# x = 1
