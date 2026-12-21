#!/usr/bin/env python3
"""Score recorded search results against the expected source and complete line range."""

import argparse
import hashlib
import json
from pathlib import Path


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def matches(result, expected, sources, source_lines):
    source = sources[expected["sourceKey"]]
    range_matches = (
        result["sourceKey"] == expected["sourceKey"]
        and result["revision"] == source["revision"]
        and result["traceable"]
        and result["startLine"] <= expected["startLine"]
        and result["endLine"] >= expected["endLine"]
    )
    if not range_matches or "text" not in result:
        return range_matches
    # A passage can start or end midway through a long source line.
    lines = source_lines[expected["sourceKey"]]
    label = "".join(lines[expected["startLine"] - 1:expected["endLine"]]).rstrip("\r\n")
    return label in result["text"]


def score(directory, results_path):
    snapshot = load_json(directory / "snapshot.json")
    questions = load_json(directory / "questions.json")
    results = load_json(results_path)
    if not snapshot["id"] == questions["id"] == results["id"]:
        raise ValueError("The source snapshot, questions and results have different IDs.")

    sources = {source["sourceKey"]: source for source in snapshot["sources"]}
    source_lines = {}
    for key, source in sources.items():
        content = (directory / "documents" / key).read_bytes()
        if hashlib.sha256(content).hexdigest() != source["sha256"]:
            raise ValueError(f"Source has changed: {key}")
        source_lines[key] = content.decode("utf-8").splitlines(keepends=True)
    modes = ("text", "semantic")
    expected_runs = {
        (question["id"], mode)
        for question in questions["queries"]
        for mode in modes
    }
    recorded_runs = {}
    for run in results["runs"]:
        key = (run["queryId"], run["mode"])
        if key not in expected_runs or key in recorded_runs:
            raise ValueError(f"Unexpected or duplicate search: {key}")
        recorded_runs[key] = run

    totals = {}
    corrected = []
    excerpts = 0
    traceable = 0
    for question in questions["queries"]:
        for mode in modes:
            group = totals.setdefault(question["group"], {})
            measurement = group.setdefault(mode, {"hits": 0, "questions": 0})
            measurement["questions"] += 1
            run = recorded_runs.get((question["id"], mode))
            if run is None:
                continue  # Missing runs count as misses.
            returned = run["results"]
            for result in returned:
                excerpts += 1
                source = sources.get(result["sourceKey"])
                if source and source["revision"] == result["revision"] and result["traceable"]:
                    traceable += 1

            hit = any(
                matches(result, expected, sources, source_lines)
                for result in returned[:5]
                for expected in question["acceptable"]
            )
            measurement["hits"] += int(hit)
            if "hit" in run and hit != run["hit"]:
                corrected.append({"queryId": question["id"], "mode": mode, "hit": hit})

    return {
        "id": snapshot["id"],
        "labelStatus": questions["labelStatus"],
        "scoring": "A hit requires a traceable result containing the entire expected line range in the exact source revision, within the first five results.",
        "totals": totals,
        "recordedTraceability": {"matchingExcerpts": traceable, "returnedExcerpts": excerpts},
        "missingRuns": len(expected_runs - recorded_runs.keys()),
        "correctedRecordedHits": corrected,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Directory with snapshot.json and questions.json")
    parser.add_argument("--results", type=Path, help="Results file (defaults to results.json in the directory)")
    args = parser.parse_args()
    results_path = args.results or args.directory / "results.json"
    print(json.dumps(score(args.directory, results_path), indent=2))


if __name__ == "__main__":
    main()
