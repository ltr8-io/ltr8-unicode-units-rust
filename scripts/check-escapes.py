"""Holds src/escaped.rs to two other statements of the escaped set.

1. The hub's own list of ranges, `ESCAPED` of its conformance/tools/write_cases.py: every code
   point is escaped by one if and only if by the other.
2. The General_Category of the Unicode that this Python has: every code point of Cc, Cf, Cs, Zl or
   Zp is in the table. The table may hold more, the ranges Unicode reserves, and it never holds
   fewer. A version of Unicode that assigns a format character outside the table fails here.

usage: check-escapes.py HUB_CONFORMANCE_TOOLS_DIR
"""

import importlib.util
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = [
    (int(a, 16), int(b, 16))
    for a, b in re.findall(
        r"\((0x[0-9A-F]+), (0x[0-9A-F]+)\)", (ROOT / "src/escaped.rs").read_text()
    )
]


def in_table(point: int) -> bool:
    return any(low <= point <= high for low, high in TABLE)


def hub_ranges(tools: Path):
    spec = importlib.util.spec_from_file_location("write_cases", tools / "write_cases.py")
    module = importlib.util.module_from_spec(spec)
    sys.path.insert(0, str(tools))
    sys.modules["write_cases"] = module
    spec.loader.exec_module(module)
    return module.ESCAPED


def main() -> None:
    ranges = hub_ranges(Path(sys.argv[1]))
    hub = set()
    for low, high in ranges:
        hub.update(range(low, high + 1))
    ours = {point for low, high in TABLE for point in range(low, high + 1)}
    if hub != ours:
        sys.exit(f"the table and the hub's ESCAPED differ at {sorted(hub ^ ours)[:10]}")
    missing = [
        point
        for point in range(0x110000)
        if unicodedata.category(chr(point)) in {"Cc", "Cf", "Cs", "Zl", "Zp"} and point not in ours
    ]
    if missing:
        version = unicodedata.unidata_version
        sys.exit(f"Unicode {version} assigns what the table lacks: {missing[:10]}")
    print(
        "the table is the hub's, and holds every Cc, Cf, Cs, Zl and Zp of Unicode "
        + unicodedata.unidata_version
    )


main()
