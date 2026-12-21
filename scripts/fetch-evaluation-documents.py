#!/usr/bin/env python3
"""Fetch the public documents pinned by an evaluation snapshot."""

import argparse
import hashlib
import json
from pathlib import Path
from urllib.parse import quote, urlsplit
from urllib.request import urlopen


def get_document(source):
    reference = urlsplit(source["reference"])
    parts = reference.path.split("/", 5)
    if reference.scheme != "https" or reference.netloc != "github.com" or len(parts) != 6:
        raise ValueError(f"Invalid pinned source reference: {source['sourceKey']}")
    _, owner, repository, marker, revision, path = parts
    if marker != "blob" or revision != source["revision"] or path != source["sourcePath"]:
        raise ValueError(f"Source reference does not match the snapshot: {source['sourceKey']}")
    if len(revision) != 40 or any(c not in "0123456789abcdef" for c in revision):
        raise ValueError("An immutable Git revision is required.")
    url = f"https://raw.githubusercontent.com/{owner}/{repository}/{revision}/{quote(path, safe='/')}"
    with urlopen(url, timeout=30) as response:
        return response.read(source["bytes"] + 1)


def verify(source, data):
    if len(data) != source["bytes"] or hashlib.sha256(data).hexdigest() != source["sha256"]:
        raise ValueError(f"Document does not match its saved digest: {source['sourceKey']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    snapshot = json.loads((args.directory / "snapshot.json").read_text(encoding="utf-8"))
    root = (args.directory / "documents").resolve()
    for source in snapshot["sources"]:
        target = (root / source["sourceKey"]).resolve()
        if not target.is_relative_to(root):
            raise ValueError("A source path leaves the evaluation directory.")
        if target.exists():
            verify(source, target.read_bytes())
            continue
        data = get_document(source)
        verify(source, data)
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as file:
            file.write(data)
    print(f"Verified {len(snapshot['sources'])} pinned documents.")


if __name__ == "__main__":
    main()
