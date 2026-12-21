#!/usr/bin/env python3
"""Restore a copy of the isolated Documents pilot and test model unavailability."""

import argparse
import json
from pathlib import Path
import secrets
import socket
import subprocess
from tempfile import TemporaryDirectory
import time
from uuid import uuid4

from qualify import BASE, DOMAIN, Pilot, check_citation, pair, request, require

PROJECT = "yaker-documents-pilot"
POSTGRES = f"{PROJECT}-postgres-1"
YAKER = f"{PROJECT}-yaker-1"
COPY_URL = "http://127.0.0.1:8084/"


def docker(*args, payload=None):
    return subprocess.run(
        ("docker", *args), input=payload, stdout=subprocess.PIPE, check=True,
    ).stdout


def container(name, service):
    (config,) = json.loads(docker("inspect", name))
    labels = config["Config"]["Labels"]
    require(labels["com.docker.compose.project"] == PROJECT and
            labels["com.docker.compose.service"] == service, f"{name} is outside the pilot")
    return config


def wait_ready(name, url):
    deadline = time.monotonic() + 40
    while time.monotonic() < deadline:
        if docker("inspect", "--format", "{{.State.Status}}", name).strip() != b"running":
            raise RuntimeError(f"{name} stopped before readiness")
        try:
            if request(url + "health/ready")[0] == 200:
                return
        except OSError:
            pass
        time.sleep(0.25)
    raise TimeoutError(f"{name} readiness")


def check_copy(pilot, withdrawn, surviving, mode):
    url = f"{COPY_URL}v1/domains/{DOMAIN}/search/restricted"
    status, body = request(url, "POST", {
        "query": "preaviso 30 días naturales FAC-2027-014",
        "mode": mode,
        "sourceRevisions": [pair(withdrawn), pair(surviving)],
    }, pilot.tokens["Reader"])
    require(status == 200 and body["results"], f"restored {mode} did not return its control")
    for hit in body["results"]:
        require(pair(hit) == pair(surviving), f"restored {mode} returned a retired or unrelated revision")
        check_citation(hit, surviving)


def check_retirement_receipt(pilot, document, base=BASE):
    status, _, headers = pilot.withdraw_receipt(document, base)
    require(status == 204 and headers.get("Yaker-Withdrawal-Semantics") == "revision-retirement-v1",
            "withdrawal did not confirm exact revision retirement")


def challenge(pilot, documents, work):
    pg = container(POSTGRES, "postgres")
    app = container(YAKER, "yaker")
    withdrawn, surviving = documents["invoice"], documents["lease"]
    status, body = pilot.search("FAC-2027-014", "text", [pair(withdrawn)])
    require(status == 200 and body["results"], "the backup must contain a searchable synthetic invoice")
    for hit in body["results"]:
        require(pair(hit) == pair(withdrawn), "the recovery control has an unexpected source")
        check_citation(hit, withdrawn)
    backup = docker("exec", POSTGRES, "pg_dump", "-U", "yaker", "-Fc", "yaker")
    check_retirement_receipt(pilot, withdrawn)
    late = {"sourceKey": f"document-{uuid4()}", "revision": "publication-1"}
    for _ in range(2):
        check_retirement_receipt(pilot, late)

    def reject_late_publication(base):
        status, body = request(f"{base}v1/domains/{DOMAIN}/sources/{late['sourceKey']}", "PUT", {
            "revision": late["revision"],
            "expectedRevision": None,
            "mediaType": "text/plain",
            "text": "Aviso sintético cuya publicación llegó después de la retirada.",
        }, pilot.tokens["Publisher"])
        require(status == 409 and body["error"]["code"] == "revision_reused",
                f"late publication returned {status} instead of revision_reused")

    reject_late_publication(BASE)

    suffix = secrets.token_hex(5)
    database = f"{PROJECT}-restore-pg-{suffix}"
    candidate = f"{PROJECT}-restore-app-{suffix}"
    volume = f"{PROJECT}-restore-journal-{suffix}"
    password = secrets.token_hex(24)
    pg_env = work / "postgres.env"
    pg_env.write_text(f"POSTGRES_USER=yaker\nPOSTGRES_DB=yaker\nPOSTGRES_PASSWORD={password}\n")
    pg_env.chmod(0o600)
    env_file = work / "yaker.env"
    env = dict(item.split("=", 1) for item in app["Config"]["Env"] if item.startswith("YAKER_"))
    (journal_mount,) = [m for m in app["Mounts"] if m["Destination"] == "/var/lib/yaker"]
    require(journal_mount["Name"] == f"{PROJECT}_journal", "unexpected live journal volume")
    grants = Path(__file__).with_name("grants.toml").resolve()
    created = []
    try:
        # Keep the older database and newer journal separate.
        docker("cp", f"{YAKER}:/var/lib/yaker/withdrawals.jsonl", str(work / "withdrawals.jsonl"))
        docker("volume", "create", volume)
        created.append(("volume", volume))
        docker("run", "--rm", "--network", "none", "-v", f"{volume}:/journal",
               "-v", f"{work}:/snapshot:ro", "--entrypoint", "install", pg["Image"],
               "-o", "65532", "-g", "65532", "-m", "0600", "/snapshot/withdrawals.jsonl", "/journal/withdrawals.jsonl")
        docker("run", "-d", "--rm", "--name", database, "-p", "127.0.0.1::5432",
               "--env-file", str(pg_env), pg["Image"])
        created.append(("container", database))
        for _ in range(40):
            ready = docker("exec", database, "sh", "-c",
                           "pg_isready -h 127.0.0.1 -U yaker -d yaker >/dev/null && echo ready || true").strip()
            if ready == b"ready":
                break
            time.sleep(0.25)
        else:
            raise TimeoutError("restored PostgreSQL did not start")
        docker("exec", "-i", database, "pg_restore", "--exit-on-error", "-U", "yaker", "-d", "yaker",
               payload=backup)
        address = docker("port", database, "5432/tcp").decode().strip()
        require(address.startswith("127.0.0.1:"), "restore database was not published on loopback")
        env.update(YAKER_BIND="127.0.0.1:8084",
                   YAKER_DATABASE_URL=f"postgres://yaker:{password}@{address}/yaker")

        def start_copy(name):
            env_file.write_text("".join(f"{key}={value}\n" for key, value in env.items()))
            env_file.chmod(0o600)
            docker("run", "-d", "--rm", "--name", name, "--network", "host", "--read-only",
                   "--env-file", str(env_file), "-v", f"{grants}:/etc/yaker/grants.toml:ro",
                   "-v", f"{volume}:/var/lib/yaker", app["Image"])
            created.append(("container", name))
            wait_ready(name, COPY_URL)

        start_copy(candidate)
        reject_late_publication(COPY_URL)
        check_retirement_receipt(pilot, late, COPY_URL)
        for mode in ("text", "semantic"):
            check_copy(pilot, withdrawn, surviving, mode)
        logs = subprocess.run(("docker", "logs", candidate), capture_output=True, check=True)
        require(b"re-applied a withdrawal" in logs.stdout + logs.stderr, "startup did not report journal replay")
        docker("stop", candidate)
        created.pop()

        with socket.socket() as unavailable:
            # Reserve an unused local port without a listener to make only the copy degraded.
            unavailable.bind(("127.0.0.1", 0))
            env["YAKER_EMBEDDINGS_BASE_URL"] = f"http://127.0.0.1:{unavailable.getsockname()[1]}/v1"
            start_copy(f"{candidate}-degraded")
            check_copy(pilot, withdrawn, surviving, "text")
            url = f"{COPY_URL}v1/domains/{DOMAIN}/search/restricted"
            query = {"query": "preaviso 30 días", "mode": "semantic",
                     "sourceRevisions": [pair(surviving)]}
            status, body = request(url, "POST", query, pilot.tokens["Reader"])
            require(status == 503 and body["error"]["code"] == "embeddings_unavailable",
                    f"semantic degradation returned {status}")
            query["sourceRevisions"] = []
            require(request(url, "POST", query, pilot.tokens["Reader"]) == (200, {"results": []}),
                    "empty semantic scope did not survive the outage")
        require(request(BASE + "health/ready")[0] == 200, "the pilot did not remain available")
        print("204 included revision-retirement-v1 before and after restore. Late publication returned 409.")
        print("The invoice stayed withdrawn in both modes.")
        print("Text and empty scope survived model loss; semantic returned 503.")
    finally:
        for kind, name in reversed(created):
            subprocess.run(
                ("docker", "container", "rm", "-f", "-v", name) if kind == "container"
                else ("docker", "volume", "rm", name),
                check=False, stdout=subprocess.DEVNULL,
            )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--env", required=True, type=Path)
    parser.add_argument("--receipt", required=True, type=Path)
    args = parser.parse_args()
    documents = json.loads(args.receipt.read_text(encoding="utf-8"))["documents"]
    # Confirm this receipt still has the exact bytes from the public synthetic fixture.
    fixture = json.loads(Path(__file__).with_name("spanish-fixture.json").read_text(encoding="utf-8"))
    require(all(documents[name]["pages"] == body["pages"] for name, body in fixture["documents"].items()),
            "receipt does not match the synthetic fixture")
    with TemporaryDirectory(prefix="yaker-documents-recovery-") as directory:
        challenge(Pilot(args.env), documents, Path(directory))


if __name__ == "__main__":
    main()
