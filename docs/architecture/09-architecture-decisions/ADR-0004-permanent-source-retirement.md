---
id: ADR-0004
title: Permanently retire one source identity
status: Proposed
date: "2026-12-22"
deciders: [juangcarmona]
---

<!-- markdownlint-disable-next-line MD025 -->
# ADR-0004: Permanently retire one source identity

## Context

Exact withdrawal fences named revisions and work already associated with the source. It permits a fresh revision under the same key. An upstream application that permanently deletes an original needs a separate retrieval-side guarantee against stale publishers and restored data.

## Decision

Add an explicit, idempotent retirement resource for the literal source key under the authenticated consumer and granted domain. Keep the existing write grant and the ordinary exact-withdrawal route. A different credential for the same consumer cannot bypass the tombstone.

Commit the PostgreSQL fence before appending the permanent journal record. This hides the active revision and invalidates pending work while a receipt is unresolved. A failed append or sync leaves the database fence pending. Repeat requests can confirm only after a journal record is durable, even when the database already excludes the source. Mark the fence confirmed and commit before returning the source-retirement receipt. Startup replays the journal before opening the API or starting workers.

Frame permanent records with a non-UTF-8 prefix followed by JSON metadata. The previous binary reads the entire file as UTF-8 before parsing any record, so even its permissive replay cannot silently skip a permanent retirement. Current readers preserve legacy revision records and reject malformed or unknown permanent frames.

## Alternatives considered

- Require exact withdrawal of every known revision. A future revision remains publishable.
- Append a new JSON field to the existing journal format. An earlier permissive reader could serve without enforcing the permanent record.
- Depend only on upstream deletion markers. Those markers preserve application access and originals. Yaker also needs to enforce the deleted identity if a publisher calls it directly.

## Consequences

- A pending fence is effective without a receipt. Retry the same source key after an interrupted request. A confirmed receipt does not expire with text retention.
- Retain the current independent journal when restoring PostgreSQL. Require the retained journal explicitly when recovering an older database. A runtime that cannot replay permanent records cannot serve against that journal.
- Permanent retirement applies to one source identity. The application uses a new source ID for a new original and remains responsible for authorization, deletion markers and physical file cleanup.

## References

- [Permanent source retirement Product Change](../../product/changes/active/chg-permanent-source-retirement/change.md)
- [Withdrawal and recovery runtime](../06-runtime-view/README.md)
