"""Plants one wrong answer of each kind the reader compares, or a fault of layout, in a copy of the
hub's suite, and prints the id of each case it changed, or the name of the file, one a line.

Each wrong answer is planted in a case that the reader runs, and that nothing else would refuse:
the answer is changed in one place. A case the port declares it lacks is never chosen: one that
holds a lone surrogate, one of the four steps or of the first lone surrogate, and one of an option
below 0.

usage: plant-answers.py answers|layout HUB_CASES_DIR OUT_DIR [LTR8CASES_PY]
"""

import json
import shutil
import sys
from pathlib import Path

LACKED_FORMATS = {
    "code-point-at",
    "code-point-before",
    "next-code-point-index",
    "previous-code-point-index",
    "first-lone-surrogate",
}
COUNTS = [
    "code-points",
    "utf16-units",
    "utf8-octets",
    "utf8-maximal-subpart",
    "utf16-index-of-code-point",
    "code-point-index-of-utf16",
    "octet-index-of-code-point",
    "code-point-index-of-octet",
]
BOUNDS = [
    "code-points-more-than",
    "code-points-fewer-than",
    "utf8-octets-more-than",
    "utf8-octets-fewer-than",
]
TEXTS = ["quotation", "escape", "code-point-name"]
REASONS = ["INVALID_START", "INVALID_CONTINUATION", "TRUNCATED"]


def load(directory: Path):
    paths = sorted(directory.glob("*.json"))
    return [(p, json.loads(p.read_text(encoding="ascii"))) for p in paths]


def has_array(value) -> bool:
    if isinstance(value, list):
        return True
    if isinstance(value, dict):
        return any(has_array(v) for v in value.values())
    return False


def runs(case) -> bool:
    """Whether the reader runs the case: it is none that the port declares it lacks."""
    if has_array(case) or case["format"] in LACKED_FORMATS:
        return False
    return not any(isinstance(v, int) and v < 0 for v in case.get("options", {}).values())


def answers(loaded, tools):
    taken: set[str] = set()
    touched: set[Path] = set()
    planted: list[str] = []

    def plant(label, fits, mutate):
        for path, data in loaded:
            for case in data["cases"]:
                if case["id"] not in taken and runs(case) and fits(case):
                    mutate(case)
                    taken.add(case["id"])
                    touched.add(path)
                    planted.append(case["id"])
                    return
        raise SystemExit(f"no case to plant: {label}")

    accepted = lambda c: "accepted" in c
    refusal = lambda c: "refused" in c
    octets = lambda c: "octets" in c

    for fmt in COUNTS:
        plant(
            f"{fmt} count",
            lambda c, fmt=fmt: c["format"] == fmt and accepted(c),
            lambda c: c.update(accepted=c["accepted"] + 1),
        )
        plant(
            f"{fmt} count, the other way",
            lambda c, fmt=fmt: c["format"] == fmt and accepted(c) and c["accepted"] > 0,
            lambda c: c.update(accepted=c["accepted"] - 1),
        )
    for fmt in BOUNDS:
        plant(
            f"{fmt} verdict",
            lambda c, fmt=fmt: c["format"] == fmt and accepted(c) and c["accepted"] is True,
            lambda c: c.update(accepted=False),
        )
        plant(
            f"{fmt} verdict, the other way",
            lambda c, fmt=fmt: c["format"] == fmt and accepted(c) and c["accepted"] is False,
            lambda c: c.update(accepted=True),
        )
        if fmt.startswith("code-points"):
            plant(
                f"{fmt} verdict of octets",
                lambda c, fmt=fmt: c["format"] == fmt and octets(c) and accepted(c),
                lambda c: c.update(accepted=not c["accepted"]),
            )
    for fmt in TEXTS:
        plant(
            f"{fmt} text",
            lambda c, fmt=fmt: c["format"] == fmt and accepted(c),
            lambda c: c.update(accepted=c["accepted"] + "x"),
        )
        plant(
            f"{fmt} text, shorter",
            lambda c, fmt=fmt: c["format"] == fmt and accepted(c) and len(c["accepted"]) > 1,
            lambda c: c.update(accepted=c["accepted"][:-1]),
        )
    plant(
        "a quotation of octets",
        lambda c: c["format"] == "quotation" and octets(c) and accepted(c),
        lambda c: c.update(accepted=c["accepted"][1:]),
    )
    plant(
        "an escape of octets",
        lambda c: c["format"] == "escape" and octets(c) and accepted(c),
        lambda c: c.update(accepted=c["accepted"] + "x"),
    )
    plant(
        "an accepted text of utf8-text",
        lambda c: c["format"] == "utf8-text" and accepted(c) and c["accepted"],
        lambda c: c.update(accepted=c["accepted"][:-1]),
    )
    plant(
        "the first character of an accepted text",
        lambda c: c["format"] == "utf8-text" and accepted(c) and len(c["accepted"]) > 1,
        lambda c: c.update(accepted="x" + c["accepted"][1:]),
    )
    # A reason, an index of octets, and a verdict each way.
    for reason in REASONS:
        other = REASONS[(REASONS.index(reason) + 1) % 3]
        plant(
            f"reason {reason}",
            lambda c, reason=reason: c["format"] == "utf8-text" and refusal(c)
            and c["refused"].get("reason") == reason,
            lambda c, other=other: c["refused"].update(reason=other),
        )
        plant(
            f"index of {reason}",
            lambda c, reason=reason: c["format"] == "utf8-text" and refusal(c)
            and c["refused"].get("reason") == reason and c["refused"]["index"] > 0,
            lambda c: c["refused"].update(index=c["refused"]["index"] - 1),
        )
        plant(
            f"index of {reason}, after",
            lambda c, reason=reason: c["format"] == "utf8-text" and refusal(c)
            and c["refused"].get("reason") == reason,
            lambda c: c["refused"].update(index=c["refused"]["index"] + 1),
        )
    plant(
        "an out of range index",
        lambda c: refusal(c)
        and c["refused"].get("reason") == "OUT_OF_RANGE"
        and "index" in c["format"],
        lambda c: (c.pop("refused"), c.update(accepted=0)),
    )
    plant(
        "an out of range code point",
        lambda c: c["format"] == "code-point-name" and refusal(c),
        lambda c: (c.pop("refused"), c.update(accepted="U+0000")),
    )
    plant(
        "an accepted text said to be refused",
        lambda c: c["format"] == "utf8-text" and accepted(c) and "input" in c,
        lambda c: (c.pop("accepted"), c.update(refused={"reason": "INVALID_START", "index": 0})),
    )
    plant(
        "a refusal said to be accepted",
        lambda c: c["format"] == "utf8-text" and refusal(c) and octets(c),
        lambda c: (c.pop("refused"), c.update(accepted="")),
    )
    plant(
        "an index of a refusal that is none",
        lambda c: c["format"] == "utf8-text" and refusal(c) and octets(c),
        lambda c: c.update(refused={"reason": c["refused"]["reason"]}),
    )

    for path, data in loaded:
        if path in touched:
            laid_out = tools.dump_family(data["family"], data["about"], data["cases"])
            path.write_text(laid_out, encoding="ascii")
    return planted


def layout(files):
    notes = []
    one, two = files[0], files[1]
    lines = one.read_text(encoding="ascii").split("\n")
    first = json.loads(lines[1].rstrip(","))
    second = json.loads(lines[2].rstrip(","))
    second["id"] = first["id"]
    lines[2] = json.dumps(second) + ("," if lines[2].endswith(",") else "")
    one.write_text("\n".join(lines), encoding="ascii")
    notes.append(f"{one.name}: {first['id']} appears twice")
    raw = two.read_bytes()
    two.write_bytes(raw.replace(b'"about": "', b'"about": "\xc3\xa9', 1))
    notes.append(f"{two.name}: neither printable ASCII nor a line feed")
    return notes


def main():
    kind, source, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    if out.exists():
        shutil.rmtree(out)
    shutil.copytree(source, out)
    if kind == "layout":
        notes = layout(sorted(out.glob("*.json")))
    else:
        import importlib.util

        spec = importlib.util.spec_from_file_location("ltr8cases", sys.argv[4])
        tools = importlib.util.module_from_spec(spec)
        sys.modules["ltr8cases"] = tools
        spec.loader.exec_module(tools)
        notes = answers(load(out), tools)
    print("\n".join(notes))


main()
