# Private memory and handoff pilot

This candidate runs in the existing Yaker process. Use a disposable PostgreSQL
database, two explicitly granted JWT clients and loopback HTTP. It is intended
for synthetic qualification. Its migration is additive. Document clients keep
their existing grants when the memory flag is absent.

In the grants file, assign distinct client IDs for the sender and recipient and
set `memory = true` on each. Both belong to the same consumer. Revoking the
configured client grant takes effect when the service reloads its startup
configuration. Revoking a handoff takes effect in its database transaction.

| Operation | Request |
| --- | --- |
| Create a private space | `POST /v1/memory/spaces` with `purpose` and `expiresAt` |
| Create or replace an entry | `PUT /v1/memory/spaces/{space}/entries/{entry}` with `text` and `expectedRevision` |
| Read current or retained revision | `GET` on the entry or its `/revisions/{revision}` |
| List or filter current notes | `POST` on the space’s `/snapshots` with `{}` or a `query` string, then `GET` the returned snapshot with optional `after` and `limit` |
| Withdraw an entry | `DELETE` on the entry |
| Close a space to new writes | `PUT /v1/memory/spaces/{space}/close` |
| Seal a handoff | `PUT /v1/memory/spaces/{space}/handoffs/{handoff}` with `recipient` and ordered `entries` of `entryId` and `revision` |
| Read or revoke a handoff | `GET` as recipient or `DELETE` as owner on the handoff |
| Acknowledge the exact sealed handoff | `PUT` on the handoff's `/receipt` as recipient |

Use UUIDs for client-selected entry and handoff IDs. Space IDs are server-issued.
A new entry uses null `expectedRevision`. Subsequent writes use the observed
revision. A repeated identical write or receipt is idempotent while its binding
remains current. Replacing or withdrawing a required entry withholds the
handoff. The recipient never gains access to the rest of the private space.

Listing snapshots pin eligible revisions for ten minutes. New entries do not
change an existing snapshot. Withdrawn entries disappear immediately. Optional
queries perform text matching within the owned space without using embeddings.

Each space requires a caller-selected expiry up to 30 days. This is a local pilot
ceiling, not a production retention policy. The candidate bounds entries to 8
KiB, revisions to 32 per entry, entries to 128 per space, and each sealed manifest
to 16 entries. Direct retrieval returns every item in that manifest. Expiry and
withdrawal suppress access but retain records in PostgreSQL. Restoring an older
database could undo those decisions, so keep this slice synthetic until the
separate recovery policy is implemented and qualified.

The native tests use the repository's existing JWT and PostgreSQL fixtures.
The connected test runs the independently maintained Herd fixture consumer and
uses a previously approved local Dolphin rehearsal. It needs no model calls.

```bash
DATABASE_URL=<disposable-postgres-url> \
HERD_DOLPHIN_EXCHANGE=<herd-checkout>/run/dolphin_memory_exchange.py \
HERD_DOLPHIN_SESSION=<approved-synthetic-rehearsal> \
cargo test --locked -p yaker --test memory -- --include-ignored
```
