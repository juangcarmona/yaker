#!/usr/bin/env python3
"""Exercise the local candidate with synthetic documents and a real embeddings route."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import time
from urllib.error import HTTPError
from urllib.parse import quote, urlencode
from urllib.request import HTTPRedirectHandler, ProxyHandler, Request, build_opener
from uuid import uuid4

BASE = "http://127.0.0.1:8083/"
TOKEN = "http://127.0.0.1:18084/realms/yaker-documents-pilot/protocol/openid-connect/token"
DOMAIN = "household-documents-pilot"


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *_args, **_kwargs):
        return None


HTTP = build_opener(ProxyHandler({}), NoRedirect())


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def request_with_headers(url, method="GET", body=None, token=None, form=False):
    headers = {"Accept": "application/json"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    if body is not None:
        if form:
            data = urlencode(body).encode()
            headers["Content-Type"] = "application/x-www-form-urlencoded"
        else:
            data = json.dumps(body, ensure_ascii=False).encode()
            headers["Content-Type"] = "application/json"
    else:
        data = None
    try:
        response = HTTP.open(Request(url, data, headers, method=method), timeout=20)
    except HTTPError as error:
        response = error
    with response:
        payload = response.read()
        return response.status, json.loads(payload) if payload else None, response.headers


def request(url, method="GET", body=None, token=None, form=False):
    return request_with_headers(url, method, body, token, form)[:2]


class Pilot:
    def __init__(self, path):
        settings = dict(
            line.split("=", 1) for line in path.read_text(encoding="utf-8").splitlines()
            if line and not line.startswith("#")
        )
        require(settings["Yaker__BaseUrl"] == BASE, "expected the isolated Yaker pilot")
        require(settings["Yaker__TokenEndpoint"] == TOKEN, "expected the isolated Keycloak pilot")
        require(settings["Yaker__Domain"] == DOMAIN, "expected the isolated Documents domain")
        self.tokens = {}
        for role in ("Publisher", "Reader"):
            status, response = request(TOKEN, "POST", {
                "grant_type": "client_credentials",
                "client_id": settings[f"Yaker__{role}__ClientId"],
                "client_secret": settings[f"Yaker__{role}__ClientSecret"],
            }, form=True)
            require(status == 200 and "access_token" in response, f"cannot obtain {role} token")
            self.tokens[role] = response["access_token"]

    def call(self, method, path, body=None, role="Reader", domain=DOMAIN):
        return request(f"{BASE}v1/domains/{domain}/{path}", method, body, self.tokens.get(role))

    def publish(self, document, expected=None, role="Publisher"):
        return self.call("PUT", f"sources/{document['sourceKey']}", {
            "revision": document["revision"],
            "expectedRevision": expected,
            "mediaType": "text/plain",
            "text": "\n\n".join(document["pages"]),
            "reference": document["reference"],
        }, role)

    def settle(self, operation):
        deadline = time.monotonic() + 50
        while time.monotonic() < deadline:
            status, body = self.call("GET", f"operations/{operation}", role="Publisher")
            require(status == 200, f"poll returned {status}")
            if body["state"] == "ready":
                return body
            require(body["state"] == "pending", f"indexing operation failed: {body['failure']}")
            time.sleep(0.2)
        raise TimeoutError("indexing operation did not settle")

    def search(self, query, mode, pairs, *, path="search/restricted", role="Reader", domain=DOMAIN):
        return self.call("POST", path, {
            "query": query, "mode": mode, "limit": 5, "sourceRevisions": pairs,
        }, role, domain)

    def withdraw(self, document):
        return self.withdraw_receipt(document)[:2]

    def withdraw_receipt(self, document, base=BASE):
        expected = quote(document["revision"], safe="")
        url = f"{base}v1/domains/{DOMAIN}/sources/{document['sourceKey']}?expectedRevision={expected}"
        return request_with_headers(url, "DELETE", token=self.tokens["Publisher"])


def pair(document):
    return {field: document[field] for field in ("sourceKey", "revision")}


def check_citation(hit, document):
    require(hit["reference"] == document["reference"], "unexpected reference")
    text_lines = "\n\n".join(document["pages"]).split("\n")
    first, last = hit["startLine"], hit["endLine"]
    require(1 <= first <= last <= len(text_lines), "cite range is outside the revision")
    require(hit["text"] in "\n".join(text_lines[first - 1:last]), "cite text differs from the publication")


def verify_question(pilot, question, documents, mode):
    start = time.monotonic()
    status, body = pilot.search(question[f"{mode}Query"], mode, [pair(d) for d in documents.values()])
    elapsed_ms = round((time.monotonic() - start) * 1000, 1)
    require(status == 200, f"{question['id']} in {mode} returned {status}: {body}")
    expected = documents[question["document"]]
    page_index = question["page"] - 1
    expected_page = expected["pages"][page_index]
    require(question["evidence"] in expected_page, "incorrect fixture page map")
    page_start = 1 + sum(page.count("\n") + 2 for page in expected["pages"][:page_index])
    page_end = page_start + expected_page.count("\n")
    indexed = {(d["sourceKey"], d["revision"]): d for d in documents.values()}
    rank = None
    for i, hit in enumerate(body["results"], start=1):
        document = indexed[(hit["sourceKey"], hit["revision"])]
        check_citation(hit, document)
        if rank is None and pair(hit) == pair(expected):
            if hit["startLine"] <= page_end and hit["endLine"] >= page_start and question["evidence"] in hit["text"]:
                rank = i
    return {"id": question["id"], "mode": mode, "rank": rank, "page": question["page"],
            "evidence": question["evidence"], "latencyMs": elapsed_ms}


def qualify(pilot, fixture, report):
    documents = {}
    for name, body in fixture["documents"].items():
        key = f"document-{uuid4()}"
        documents[name] = dict(body, sourceKey=key, revision="publication-1",
                               reference=f"domusmind:document/{key}/publication-1")
    report["documents"] = documents
    report["largestPublicationBytes"] = max(
        len("\n\n".join(doc["pages"]).encode()) for doc in documents.values())
    menu = documents["menu"]

    with ThreadPoolExecutor(max_workers=2) as pool:
        copies = list(pool.map(pilot.publish, (menu, menu)))
    require(sorted(status for status, _ in copies) == [200, 202], "repeat publication was not idempotent")
    require(copies[0][1]["id"] == copies[1][1]["id"], "repeat publication returned another receipt")
    require(pilot.settle(copies[0][1]["id"])["activeRevision"] == menu["revision"],
            "unexpected active menu revision")
    for name in ("lease", "invoice"):
        status, body = pilot.publish(documents[name])
        require(status == 202, f"fresh {name} did not queue")
        require(pilot.settle(body["id"])["activeRevision"] == documents[name]["revision"],
                f"unexpected active {name} revision")
    status, split = pilot.search("preaviso inventario llaves", "text", [pair(documents["lease"])])
    ranges = {(hit["startLine"], hit["endLine"]) for hit in split["results"]} if status == 200 else set()
    require(len(ranges) >= 2, "long lease did not yield separately cited passages")
    for hit in split["results"]:
        check_citation(hit, documents["lease"])
    report["leasePassagesObserved"] = len(ranges)

    pairs = [pair(d) for d in documents.values()]
    for path, role, domain, expected in (
        ("search", "Reader", DOMAIN, 403),
        ("search/restricted", "Publisher", DOMAIN, 403),
        ("search/restricted", "Anonymous", DOMAIN, 401),
        ("search/restricted", "Reader", "outside-pilot", 403),
    ):
        status, _ = pilot.search("lentejas", "text", pairs, path=path, role=role, domain=domain)
        require(status == expected, f"{role} on {path}/{domain} returned {status}")
    require(pilot.publish(menu, role="Reader")[0] == 403, "reader could publish")
    require(pilot.search("lentejas", "semantic", []) == (200, {"results": []}),
            "explicit empty scope did not return an empty result")
    for mode in ("text", "semantic"):
        status, body = pilot.search("mantenimiento del ascensor FAC-2027-014", mode, [pair(menu)])
        require(status == 200, f"single-document scope failed in {mode}")
        require(all(pair(hit) == pair(menu) for hit in body["results"]),
                f"source outside the asserted scope in {mode}")

    report["queries"] = [
        verify_question(pilot, question, documents, mode)
        for question in fixture["questions"] for mode in ("text", "semantic")
    ]

    updated = dict(menu, revision="publication-2",
                   reference=f"domusmind:document/{menu['sourceKey']}/publication-2",
                   pages=[page.replace("lentejas estofadas", "garbanzos con verduras") for page in menu["pages"]])
    status, receipt = pilot.publish(updated, menu["revision"])
    require(status == 202, "replacement did not queue")
    require(pilot.settle(receipt["id"])["activeRevision"] == updated["revision"],
            "replacement did not become active")
    require(pilot.publish(updated, menu["revision"])[1]["id"] == receipt["id"],
            "replacement retry changed the receipt")
    require(pilot.withdraw(menu)[0] == 409, "old revision precondition allowed withdrawal of the replacement")
    for mode in ("text", "semantic"):
        require(pilot.search("lentejas del martes", mode, [pair(menu)]) == (200, {"results": []}),
                f"superseded menu still searchable in {mode}")
        status, body = pilot.search("garbanzos con verduras", mode, [pair(updated)])
        require(status == 200 and any("garbanzos con verduras" in hit["text"] for hit in body["results"]),
                f"replacement answer missing in {mode}")
        for hit in body["results"]:
            check_citation(hit, updated)

    for _ in range(2):
        require(pilot.withdraw(updated)[0] == 204, "withdrawal did not settle idempotently")
    require(pilot.publish(updated, menu["revision"])[0] == 409,
            "publication retried after withdrawal became eligible")
    for mode in ("text", "semantic"):
        require(pilot.search("garbanzos con verduras", mode, [pair(updated)]) == (200, {"results": []}),
                f"withdrawn menu still searchable in {mode}")

    report["withdrawnMenu"] = pair(updated)
    report["checks"] = ["auth boundaries", "parallel exact replay", "citation round-trip",
                        "expected revision", "replacement", "idempotent withdrawal"]
    require(all(row["rank"] is not None and row["rank"] <= 3 for row in report["queries"]),
            "at least one labelled passage missed the top three")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--env", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    fixture = json.loads(Path(__file__).with_name("spanish-fixture.json").read_text(encoding="utf-8"))
    report = {"utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "profile": "documents-pilot-bge-m3-q8-v1"}
    try:
        qualify(Pilot(args.env), fixture, report)
    finally:
        args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Documents pilot qualified. Synthetic evidence: {args.output}")


if __name__ == "__main__":
    main()
