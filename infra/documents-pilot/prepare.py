#!/usr/bin/env python3
"""Prepare the separate, synthetic Documents pilot on the local host."""

import argparse
import json
import os
from pathlib import Path
import secrets

REALM = "yaker-documents-pilot"
ISSUER = f"http://127.0.0.1:18084/realms/{REALM}"
CLIENTS = {"Publisher": "documents-publisher", "Reader": "documents-reader"}


def service_client(client_id, secret):
    return {
        "clientId": client_id,
        "protocol": "openid-connect",
        "enabled": True,
        "publicClient": False,
        "clientAuthenticatorType": "client-secret",
        "secret": secret,
        "standardFlowEnabled": False,
        "implicitFlowEnabled": False,
        "directAccessGrantsEnabled": False,
        "serviceAccountsEnabled": True,
        "fullScopeAllowed": False,
        "protocolMappers": [{
            "name": REALM,
            "protocol": "openid-connect",
            "protocolMapper": "oidc-audience-mapper",
            "config": {
                "included.custom.audience": REALM,
                "access.token.claim": "true",
                "id.token.claim": "false",
            },
        }],
    }


def write_private(path, content):
    temp = path.with_suffix(".tmp")
    with temp.open("w", encoding="utf-8") as file:
        file.write(content)
    temp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runtime", type=Path)
    args = parser.parse_args()
    os.umask(0o077)
    runtime = args.runtime.resolve()
    runtime.mkdir(parents=True, exist_ok=True)
    if runtime.stat().st_uid != os.getuid() or runtime.stat().st_mode & 0o077:
        parser.error("use an owner-only runtime directory")
    if os.getuid() != 1000:
        parser.error("run as the owner of the Keycloak container import (UID 1000)")

    secrets_file = runtime / "credentials.json"
    if not secrets_file.exists():
        credentials = {role: secrets.token_hex(24) for role in (*CLIENTS, "Postgres")}
        try:
            with secrets_file.open("x", encoding="utf-8") as file:
                json.dump(credentials, file)
        except FileExistsError:
            pass
    credentials = json.loads(secrets_file.read_text(encoding="utf-8"))
    write_private(runtime / "realm.json", json.dumps({
        "realm": REALM,
        "enabled": True,
        "sslRequired": "none",
        "registrationAllowed": False,
        "resetPasswordAllowed": False,
        "accessTokenLifespan": 300,
        "clients": [service_client(client_id, credentials[role]) for role, client_id in CLIENTS.items()],
    }))
    write_private(runtime / "compose.env", "\n".join((
        f"PILOT_RUNTIME={json.dumps(str(runtime))}",
        f"PILOT_POSTGRES_PASSWORD={credentials['Postgres']}",
        "",
    )))
    env = {
        "Yaker__Enabled": "true",
        "Yaker__BaseUrl": "http://127.0.0.1:8083/",
        "Yaker__TokenEndpoint": f"{ISSUER}/protocol/openid-connect/token",
        "Yaker__Domain": "household-documents-pilot",
    }
    for role, client_id in CLIENTS.items():
        env[f"Yaker__{role}__ClientId"] = client_id
        env[f"Yaker__{role}__ClientSecret"] = credentials[role]
    write_private(runtime / "domusmind.env", "".join(f"{key}={value}\n" for key, value in env.items()))
    print(f"Pilot configuration ready in {runtime}")


if __name__ == "__main__":
    main()
