#!/usr/bin/env python3
"""Verify the synthetic Documents pilot across an ordered stop and recreation."""

import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
from uuid import uuid4

from qualify import Pilot, TOKEN, check_citation, pair, request, require

QUERY = "merienda compota pera canela"
TEXT = "Menú sintético de continuidad. La merienda es compota de pera con canela."


def withdraw(pilot, document):
    status, _, headers = pilot.withdraw_receipt(document)
    require(status == 204 and headers.get("Yaker-Withdrawal-Semantics") == "revision-retirement-v1",
            "expected the exact retirement receipt")


def lookup(pilot, document, expect_hit):
    for mode in ("text", "semantic"):
        status, response = pilot.search(QUERY, mode, [pair(document)])
        require(status == 200 and bool(response["results"]) == expect_hit, f"unexpected {mode} matches")
        for hit in response["results"]:
            require(pair(hit) == pair(document), f"unexpected {mode} revision")
            check_citation(hit, document)


def reject_late(pilot, document):
    status, body = pilot.publish(document)
    require(status == 409 and body["error"]["code"] == "revision_reused",
            "the delayed publication was not durably retired")


def document():
    key = f"document-{uuid4()}"
    return {"sourceKey": key, "revision": "publication-1", "pages": [TEXT],
            "reference": f"domusmind:document/{key}/publication-1"}


def signing_key_ids():
    status, data = request(TOKEN.removesuffix("/token") + "/certs")
    require(status == 200 and data["keys"], "the realm did not return its JWKS")
    return sorted(key["kid"] for key in data["keys"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("seed", "verify"))
    parser.add_argument("--env", required=True, type=Path)
    parser.add_argument("--control", required=True, type=Path)
    parser.add_argument("--receipt", type=Path)
    args = parser.parse_args()
    if args.phase == "verify" and args.receipt is None:
        parser.error("--receipt is required for verification")
    pilot = Pilot(args.env)
    if args.phase == "seed":
        live, late = document(), document()
        status, receipt = pilot.publish(live)
        require(status == 202, "the fresh synthetic source did not queue")
        pilot.settle(receipt["id"])
        lookup(pilot, live, True)
        withdraw(pilot, late)
        with args.control.open("x", encoding="utf-8") as file:
            json.dump({"live": live, "late": late, "keyIds": signing_key_ids()}, file)
        print("Synthetic searchable and retired controls are ready.")
        return

    control = json.loads(args.control.read_text(encoding="utf-8"))
    live, late = control["live"], control["late"]
    require(all(d["pages"] == [TEXT] and d["reference"] ==
                f"domusmind:document/{d['sourceKey']}/{d['revision']}" for d in (live, late)),
            "controls must match the synthetic fixture")
    require(control["keyIds"] == signing_key_ids(), "the identity did not retain its signing key IDs")
    lookup(pilot, live, True)
    reject_late(pilot, late)
    withdraw(pilot, live)
    lookup(pilot, live, False)
    reject_late(pilot, live)
    args.receipt.write_text(json.dumps({
        "verifiedAt": datetime.now(timezone.utc).isoformat(),
        "scope": "synthetic Documents pilot",
        "freshReaderAndWriterTokensAccepted": True,
        "publicSigningKeyIdsPreserved": True,
        "preexistingRevisionRetrieved": ["text", "semantic"],
        "preexistingExactRetirementRejectsLatePublish": True,
        "withdrawalReceiptVerified": True,
        "postWithdrawalResultsEmpty": ["text", "semantic"],
        "latePublicationRejected": "409 revision_reused",
    }, indent=2) + "\n", encoding="utf-8")
    print("Renewed tokens, persisted identity, search in both modes and exact retirement verified.")


if __name__ == "__main__":
    main()
