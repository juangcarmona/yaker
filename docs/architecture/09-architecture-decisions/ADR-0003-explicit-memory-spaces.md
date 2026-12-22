# Isolate explicit memory from document domains

Status: Proposed. The owner approved `CHG-MEMORY-SPACES`; this record describes
the first local runtime candidate and does not approve production activation.

## Context

A legacy document-domain grant has no agent, instance or session semantics. A
handoff needs deterministic access to a complete set of revisions and a receipt
bound to its recipient. The existing document API and index remain available to
their existing clients.

## Decision

Use the existing JWT authenticator and an independent `memory = true` client
grant. The authenticated consumer and client own each private space. The API
creates its opaque ID. A caller cannot claim ownership by submitting another
agent's identity. Consumers with a shared backend credential need a trusted
identity-binding design before using that credential for several agents.

Store memory in separate PostgreSQL tables. Serialize mutations and handoff
disclosures on the space row. Exact direct reads are independent of embedding
availability. Seal up to 16 required revisions from one owned space for one
explicitly eligible recipient in its consumer. Verify every revision is current
before each delivery or receipt. Retrying an identical receipt preserves its
timestamp. A receipt records retrieval and carries no execution or approval
authority. Revocation affects further access through known references.

Use a separate disposable database and synthetic material for this cut. Expiry
and withdrawal deny reads. Memory backup restore needs its own anti-resurrection
design before real data can be admitted.

## Consequences

The existing API, grants and indexing can run with memory disabled for every
client. Neither a new service nor a new model is needed. The first candidate
covers exact private reads and writes, history, close and withdrawal, plus a
complete bounded handoff and stable private text query snapshots. Semantic
recall, shared-space controls,
multi-recipient handoffs, accepted decisions and results, physical erasure and
tested restore remain later increments. The applied product change retains all
of them.
