#!/usr/bin/env python3
"""Publish the saved documents to a disposable YAKER domain and record search results."""

import argparse
import hashlib
import json
import os
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import Request, urlopen


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


class Client:
    def __init__(self, base_url, domain, token):
        self.base_url = f"{base_url.rstrip('/')}/v1/domains/{quote(domain, safe='')}"
        self.token = token

    def request(self, method, path, body=None):
        data = json.dumps(body).encode() if body is not None else None
        request = Request(
            self.base_url + path,
            method=method,
            data=data,
            headers={"Authorization": f"Bearer {self.token}", "Content-Type": "application/json"},
        )
        try:
            with urlopen(request, timeout=60) as response:
                return response.status, json.load(response)
        except HTTPError as error:
            try:
                body = json.load(error)
            except (ValueError, UnicodeError):
                body = {}
            return error.code, body


def load_sources(directory, snapshot):
    sources = {}
    for source in snapshot["sources"]:
        path = directory / "documents" / source["sourceKey"]
        content = path.read_bytes()
        if hashlib.sha256(content).hexdigest() != source["sha256"]:
            raise ValueError(f"Source has changed: {source['sourceKey']}")
        sources[source["sourceKey"]] = (source, content.decode("utf-8"))
    return sources


def publish(client, sources, timeout):
    operations = {}
    for key, (source, text) in sources.items():
        status, response = client.request("PUT", f"/sources/{quote(key, safe='/')}", {
            "revision": source["revision"],
            "mediaType": "text/markdown",
            "text": text,
            "reference": source["reference"],
            "expectedRevision": None,
        })
        if status != 202:
            if status == 200:
                raise RuntimeError(f"{key} was already published. Use a fresh evaluation domain.")
            code = response.get("error", {}).get("code", "unknown")
            raise RuntimeError(f"Publication of {key} failed: HTTP {status} ({code})")
        operations[key] = response["id"]

    started = time.monotonic()
    states = {}
    while len(states) < len(operations):
        for key, operation in operations.items():
            if key in states:
                continue
            status, response = client.request("GET", f"/operations/{operation}")
            if status != 200:
                raise RuntimeError(f"Operation status for {key} returned HTTP {status}")
            if response["state"] in ("ready", "failed"):
                states[key] = response
        if len(states) == len(operations):
            break
        if time.monotonic() - started > timeout:
            raise TimeoutError(f"Indexing timed out: {len(states)}/{len(operations)} finished")
        time.sleep(2)
    return states


def check_excerpt(result, sources):
    entry = sources.get(result["sourceKey"])
    if not entry:
        return False
    source, text = entry
    if result["revision"] != source["revision"] or result["reference"] != source["reference"]:
        return False
    start, end = result["startLine"], result["endLine"]
    lines = text.splitlines(keepends=True)
    if not 1 <= start <= end <= len(lines):
        return False
    excerpt = result["text"]
    cited = "".join(lines[start - 1:end]).rstrip("\r\n")
    return bool(excerpt) and excerpt in cited and len(excerpt.splitlines()) == end - start + 1


def search(client, questions, sources):
    runs = []
    for question in questions["queries"]:
        for mode in ("text", "semantic"):
            started = time.monotonic()
            status, response = client.request("POST", "/search", {
                "query": question["query"], "mode": mode, "limit": 5,
            })
            elapsed = round((time.monotonic() - started) * 1000, 1)
            results = []
            if status == 200:
                for rank, result in enumerate(response["results"], 1):
                    results.append({"rank": rank, **result, "traceable": check_excerpt(result, sources)})
            run = {
                "queryId": question["id"], "group": question["group"], "mode": mode,
                "elapsedMs": elapsed, "status": status, "results": results,
            }
            if status != 200:
                run["errorCode"] = response.get("error", {}).get("code")
            runs.append(run)
    return runs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Saved documents and expected passages")
    parser.add_argument("--domain", required=True, help="Fresh domain granted to the evaluation client")
    parser.add_argument("--url", default="http://127.0.0.1:8081", help="Development API base URL")
    parser.add_argument("--output", type=Path, required=True, help="New results file")
    parser.add_argument("--configuration", type=Path, required=True, help="JSON describing the service and embedding settings")
    parser.add_argument("--timeout", type=int, default=900, help="Indexing deadline in seconds")
    args = parser.parse_args()
    if args.output.exists():
        parser.error("The results file already exists")
    token_file = os.environ.get("YAKER_EVALUATION_TOKEN_FILE")
    if not token_file:
        parser.error("Set YAKER_EVALUATION_TOKEN_FILE to a file containing an authorized development token")

    snapshot = load_json(args.directory / "snapshot.json")
    questions = load_json(args.directory / "questions.json")
    if snapshot["id"] != questions["id"]:
        raise ValueError("The source snapshot and questions have different IDs")
    sources = load_sources(args.directory, snapshot)
    configuration = load_json(args.configuration)
    client = Client(args.url, args.domain, Path(token_file).read_text().strip())
    started = time.monotonic()
    states = publish(client, sources, args.timeout)
    indexing_seconds = round(time.monotonic() - started, 2)
    runs = search(client, questions, sources)
    record = {
        "id": snapshot["id"], "labels": questions["labelStatus"],
        "snapshotSha256": hashlib.sha256((args.directory / "snapshot.json").read_bytes()).hexdigest(),
        "questionsSha256": hashlib.sha256((args.directory / "questions.json").read_bytes()).hexdigest(),
        "completedAt": datetime.now(timezone.utc).isoformat(),
        "configuration": configuration, "indexingSeconds": indexing_seconds,
        "publication": {key: {"state": value["state"], "failure": value.get("failure")} for key, value in states.items()},
        "runs": runs,
    }
    with args.output.open("x", encoding="utf-8") as file:
        json.dump(record, file, ensure_ascii=False, indent=2)
        file.write("\n")
    print(f"Indexed {sum(value['state'] == 'ready' for value in states.values())}/{len(states)} documents in {indexing_seconds}s; recorded {len(runs)} searches.")


if __name__ == "__main__":
    main()
