#!/usr/bin/env python3
"""Check this synthetic page's date, variant, dish and OCR geometry."""

import argparse
import copy
import json
from pathlib import Path
import unicodedata

FIXTURE = Path(__file__).resolve().parent
MAX_JSON_BYTES = 64 * 1024


def read_json(path):
    with path.open("rb") as stream:
        data = stream.read(MAX_JSON_BYTES + 1)
    if len(data) > MAX_JSON_BYTES:
        raise ValueError(f"{path.name} exceeds {MAX_JSON_BYTES} bytes")
    return json.loads(data)


def normalized(text):
    return " ".join(unicodedata.normalize("NFC", text).casefold().split())


def within(box, region):
    if not isinstance(box, list) or len(box) != 4:
        return False
    if any(type(value) not in (int, float) for value in box):
        return False
    x1, y1, x2, y2 = box
    left, top, right, bottom = region
    return left <= x1 < x2 <= right and top <= y1 < y2 <= bottom


def verify(expected, candidate):
    if not isinstance(candidate, dict) or type(candidate.get("pageCount")) is not int:
        raise ValueError("pageCount must be an integer")
    if candidate["pageCount"] != expected["pageCount"]:
        raise ValueError(f"expected {expected['pageCount']} page")
    facts = candidate.get("evidence")
    if not isinstance(facts, list) or len(facts) != len(expected["evidence"]):
        raise ValueError(f"expected exactly {len(expected['evidence'])} evidence records")

    unmatched = {
        (fact["page"], fact["date"], fact["variant"]): fact for fact in expected["evidence"]
    }
    for fact in facts:
        if not isinstance(fact, dict) or type(fact.get("page")) is not int:
            raise ValueError("each evidence record needs an integer page")
        if not isinstance(fact.get("date"), str) or not isinstance(fact.get("variant"), str):
            raise ValueError("each evidence record needs a date and variant")
        key = fact["page"], fact["date"], fact["variant"]
        target = unmatched.pop(key, None)
        if target is None:
            raise ValueError(f"unexpected or repeated page/date/variant {key}")
        dish = fact.get("dish")
        if not isinstance(dish, str) or normalized(dish) != normalized(target["dish"]):
            raise ValueError(f"{key}: wrong dish, expected {target['dish']!r}")
        boxes = fact.get("boxes")
        if not isinstance(boxes, dict):
            raise ValueError(f"{key}: missing anchor boxes")
        for anchor, region in target["anchors"].items():
            if not within(boxes.get(anchor), expected["regions"][region]):
                raise ValueError(f"{key}: {anchor} box outside {region}")


def self_test(expected):
    reference = read_json(FIXTURE / "reference-evidence.json")
    verify(expected, reference)
    print("PASS 4 hand-labeled records with all 16 anchor boxes")

    def rejects(label, row, field, value, reason, *, box=False):
        changed = copy.deepcopy(reference)
        changed_row = changed["evidence"][row]
        if box:
            changed_row["boxes"][field] = value
        else:
            changed_row[field] = value
        try:
            verify(expected, changed)
        except ValueError as error:
            if reason not in str(error):
                raise ValueError(f"{label} failed for the wrong reason: {error}") from error
            print(f"PASS rejected {label}: {error}")
        else:
            raise ValueError(f"{label} was accepted")

    general22, vegetarian21 = reference["evidence"][1:3]
    rejects("adjacent day dish", 0, "dish", general22["dish"], "wrong dish")
    rejects("alternate diet dish", 0, "dish", vegetarian21["dish"], "wrong dish")
    rejects("adjacent day header", 0, "day", general22["boxes"]["day"], "day box outside day21", box=True)
    rejects(
        "alternate diet header", 0, "variant", vegetarian21["boxes"]["variant"],
        "variant box outside general", box=True,
    )
    rejects(
        "adjacent dish box", 0, "dish", general22["boxes"]["dish"],
        "dish box outside general21", box=True,
    )
    rejects("wrong page", 0, "page", 2, "unexpected or repeated page/date/variant")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the hand-labeled evidence and negative cases")
    mode.add_argument("--actual", type=Path, help="check candidate evidence exported by the extractor")
    args = parser.parse_args()
    try:
        expected = read_json(FIXTURE / "expected-evidence.json")
        if args.self_test:
            self_test(expected)
        else:
            verify(expected, read_json(args.actual))
            print(f"PASS {args.actual.name}: 4 evidence records")
    except (OSError, ValueError) as error:
        parser.exit(1, f"FAIL {error}\n")


if __name__ == "__main__":
    main()
