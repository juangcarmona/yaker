---
id: CHG-MEMORY-SPACES
type: product-change
title: 'Memory spaces, explicit handoffs and accepted knowledge lifecycle'
status: applied
base-revision: 'a845623492b5ad66667dc7381bcbe6e8d750717e'
operations:
  add:
    - ACT-MEMORY-STEWARD
    - TERM-MEMORY-SPACE
    - TERM-MEMORY-ENTRY
    - TERM-HANDOFF
    - JRN-CONTINUE-WORK
    - UC-MANAGE-MEMORY
    - UC-HANDOFF
    - UC-MANAGE-ACCEPTED-KNOWLEDGE
    - BR-MEMORY-LIFECYCLE
    - BR-HANDOFF-COMPLETENESS
    - FR-MEMORY-SPACES
    - FR-HANDOFF
    - FR-ACCEPTED-KNOWLEDGE
    - FR-MEMORY-RETENTION
    - QR-MEMORY-CONTINUITY
  modify:
    - BC-RETRIEVAL
    - TERM-SCOPE
    - ACT-PUBLISHER
    - ACT-READER
    - BR-ISOLATION
    - BR-CURRENT-SOURCE
  remove: []
unaffected:
  - id: BR-COMPATIBLE-VECTORS
    cause: BC-RETRIEVAL
    relationship: applies-to
    digest: "sha256:b991795fa4f1d33f16375ba3f64a24098a7285bcd893b701c3ab43f67b805da1"
    cause-digest: "sha256:fa6327b5cd1a882fb30ce4dc796cda0a052588a4af26c2b5148c0e63eef507db"
    reason: "Existing vector compatibility remains mandatory; memory adds no profile exception."
  - id: CON-INDEPENDENCE
    cause: BC-RETRIEVAL
    relationship: applies-to
    digest: "sha256:dc18f42c83e7a4be5e9270ad5b8af9849934c9b739ee5211ea419dfa447c52bb"
    cause-digest: "sha256:fa6327b5cd1a882fb30ce4dc796cda0a052588a4af26c2b5148c0e63eef507db"
    reason: "The standalone API and replaceable consumer/provider constraints remain unchanged."
  - id: UC-PUBLISH
    cause: BC-RETRIEVAL
    relationship: bounded-context
    digest: "sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9"
    cause-digest: "sha256:fa6327b5cd1a882fb30ce4dc796cda0a052588a4af26c2b5148c0e63eef507db"
    reason: "Legacy publication remains unchanged; UC-MANAGE-MEMORY defines explicit-space publication."
  - id: UC-SEARCH
    cause: BC-RETRIEVAL
    relationship: bounded-context
    digest: "sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793"
    cause-digest: "sha256:fa6327b5cd1a882fb30ce4dc796cda0a052588a4af26c2b5148c0e63eef507db"
    reason: "Legacy single-domain search remains unchanged; memory recall has its own explicit use case."
  - id: UC-WITHDRAW
    cause: BC-RETRIEVAL
    relationship: bounded-context
    digest: "sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9"
    cause-digest: "sha256:fa6327b5cd1a882fb30ce4dc796cda0a052588a4af26c2b5148c0e63eef507db"
    reason: "Legacy withdrawal and anti-resurrection behavior remains mandatory for existing documents."
  - id: TERM-EMBEDDING-PROFILE
    cause: BC-RETRIEVAL
    relationship: defined-in
    digest: "sha256:8146bb4b688d61f08595e5d02e4500213a85660cd8c8f3aab6d702505ed36c18"
    cause-digest: "sha256:fa6327b5cd1a882fb30ce4dc796cda0a052588a4af26c2b5148c0e63eef507db"
    reason: "Memory uses the existing immutable profile definition without new encoding semantics."
  - id: FR-SOURCE-LIFECYCLE
    cause: BR-CURRENT-SOURCE
    relationship: derived-from
    digest: "sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96"
    cause-digest: "sha256:7f4eb41d234768ba80d394415e5cb7964d1321bca679ac84a1825149323eaad7"
    reason: "Existing document lifecycle checks remain valid; memory controls add separate scenarios."
  - id: FR-SOURCE-LIFECYCLE
    cause: BR-ISOLATION
    relationship: derived-from
    digest: "sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96"
    cause-digest: "sha256:de07be628c364e383d7455f8cb8065e5390a7f4f73d0d531d6d998241d103aaa"
    reason: "Existing document lifecycle checks remain valid; memory controls add separate scenarios."
  - id: FR-TRACEABLE-SEARCH
    cause: BR-ISOLATION
    relationship: derived-from
    digest: "sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e"
    cause-digest: "sha256:de07be628c364e383d7455f8cb8065e5390a7f4f73d0d531d6d998241d103aaa"
    reason: "Existing current authorized excerpt checks remain valid; direct memory/history reads are separately defined."
  - id: UC-PUBLISH
    cause: BR-CURRENT-SOURCE
    relationship: governed-by
    digest: "sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9"
    cause-digest: "sha256:7f4eb41d234768ba80d394415e5cb7964d1321bca679ac84a1825149323eaad7"
    reason: "Legacy publication remains unchanged; UC-MANAGE-MEMORY defines explicit-space publication."
  - id: UC-SEARCH
    cause: BR-CURRENT-SOURCE
    relationship: governed-by
    digest: "sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793"
    cause-digest: "sha256:7f4eb41d234768ba80d394415e5cb7964d1321bca679ac84a1825149323eaad7"
    reason: "Legacy single-domain search remains unchanged; memory recall has its own explicit use case."
  - id: UC-WITHDRAW
    cause: BR-CURRENT-SOURCE
    relationship: governed-by
    digest: "sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9"
    cause-digest: "sha256:7f4eb41d234768ba80d394415e5cb7964d1321bca679ac84a1825149323eaad7"
    reason: "Legacy withdrawal and anti-resurrection behavior remains mandatory for existing documents."
  - id: UC-PUBLISH
    cause: BR-ISOLATION
    relationship: governed-by
    digest: "sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9"
    cause-digest: "sha256:de07be628c364e383d7455f8cb8065e5390a7f4f73d0d531d6d998241d103aaa"
    reason: "Legacy publication remains unchanged; UC-MANAGE-MEMORY defines explicit-space publication."
  - id: UC-SEARCH
    cause: BR-ISOLATION
    relationship: governed-by
    digest: "sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793"
    cause-digest: "sha256:de07be628c364e383d7455f8cb8065e5390a7f4f73d0d531d6d998241d103aaa"
    reason: "Legacy single-domain search remains unchanged; memory recall has its own explicit use case."
  - id: UC-WITHDRAW
    cause: BR-ISOLATION
    relationship: governed-by
    digest: "sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9"
    cause-digest: "sha256:de07be628c364e383d7455f8cb8065e5390a7f4f73d0d531d6d998241d103aaa"
    reason: "Legacy withdrawal and anti-resurrection behavior remains mandatory for existing documents."
  - id: UC-PUBLISH
    cause: ACT-PUBLISHER
    relationship: primary-actor
    digest: "sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9"
    cause-digest: "sha256:d8a071094910fac627447846efb64b1f68a33ed682905416095ba2468739f38d"
    reason: "Legacy publication remains unchanged; UC-MANAGE-MEMORY defines explicit-space publication."
  - id: UC-WITHDRAW
    cause: ACT-PUBLISHER
    relationship: primary-actor
    digest: "sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9"
    cause-digest: "sha256:d8a071094910fac627447846efb64b1f68a33ed682905416095ba2468739f38d"
    reason: "Legacy withdrawal and anti-resurrection behavior remains mandatory for existing documents."
  - id: JRN-FIND-EVIDENCE
    cause: ACT-READER
    relationship: primary-actor
    digest: "sha256:d4296608787fbe9df78e05f2cb684b7212c01d616a68ce6d57a9d321c5d55eb5"
    cause-digest: "sha256:db6e860c5077a6cf151612cc48e1461b310c3eb6850a9430d63aa95d4028e611"
    reason: "The existing handbook journey still uses unchanged legacy publishing, search and withdrawal."
  - id: UC-SEARCH
    cause: ACT-READER
    relationship: primary-actor
    digest: "sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793"
    cause-digest: "sha256:db6e860c5077a6cf151612cc48e1461b310c3eb6850a9430d63aa95d4028e611"
    reason: "Legacy single-domain search remains unchanged; memory recall has its own explicit use case."
  - id: UC-PUBLISH
    cause: TERM-SCOPE
    relationship: uses-terms
    digest: "sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9"
    cause-digest: "sha256:307284826ed36a7e88366ef4d48bd6f4ad6888fcc9464584dc525a498123be00"
    reason: "Legacy publication remains unchanged; UC-MANAGE-MEMORY defines explicit-space publication."
  - id: UC-SEARCH
    cause: TERM-SCOPE
    relationship: uses-terms
    digest: "sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793"
    cause-digest: "sha256:307284826ed36a7e88366ef4d48bd6f4ad6888fcc9464584dc525a498123be00"
    reason: "Legacy single-domain search remains unchanged; memory recall has its own explicit use case."
  - id: UC-WITHDRAW
    cause: TERM-SCOPE
    relationship: uses-terms
    digest: "sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9"
    cause-digest: "sha256:307284826ed36a7e88366ef4d48bd6f4ad6888fcc9464584dc525a498123be00"
    reason: "Legacy withdrawal and anti-resurrection behavior remains mandatory for existing documents."
---

## Problem

Agents need context that survives a model replacement, process restart or session boundary. The current definition covers publishing, searching and withdrawing externally owned text. It does not define private memory for an agent, instance or session; complete handoffs to another participant; or acceptance, supersession and retirement of decisions and results. A search result alone cannot establish that a recipient has received the complete handoff.

## Intended Product Outcome

YAKER remains a standalone retrieval service and becomes the durable store for explicitly published memory. Authorized applications create private or shared spaces, publish versioned entries, retrieve complete entries directly, search permitted current content and control its lifecycle. Operational memory lives in YAKER. This directory defines product behavior; it is not an agent memory store.

Start with the [continuity journey](proposed/journeys/jrn-continue-work.md), the [space definition](proposed/domain/terms/term-memory-space.md) and the [five delivery increments](increments.md). The proposed artifacts describe the complete target. The increments describe how to deliver it without claiming that any increment exists today.

| Space purpose | Identity or association | Expected use |
| --- | --- | --- |
| Agent memory | Stable agent identity | Context useful across executions and model changes |
| Instance memory | A particular agent execution | Work state isolated from other executions |
| Session memory | A particular interaction or task | Context that may involve several instances |
| Handoff | Explicit sender and intended recipients | A bounded, versioned transfer of work context |
| Decisions | A named team, application or project | Proposed and accepted decisions, with supersession history |
| Results | A named team, application or project | Proposed and accepted outcomes, with evidence |

These are purposes of the same space capability, not separate services. Agent, instance and session associations do not create an access hierarchy. One participant may use several explicitly authorized spaces. Shared spaces initially stay within one consumer boundary.

## Rationale

The owner requested memory in YAKER rather than in repositories, including private agent/instance/session spaces, handoffs and shared decisions and results. The [article that prompted the discussion](https://www.linkedin.com/pulse/stateless-things-rotate-accumulating-stay-diego-oppenheimer-b2eue) motivates continuity across replaceable models. This proposal adopts that use case without assuming that all conversations or tool payloads should be retained.

Direct retrieval, explicit acceptance and revocation make the behavior checkable without asking a model to infer whether a handoff is complete or a decision is still valid. Applications decide what to submit; YAKER stores, authorizes and retrieves it. It does not autonomously summarize sessions, approve conclusions or schedule agents.

## Affected Product Areas

Six existing artifacts have complete proposed replacements: retrieval responsibility, scope, publisher and reader responsibilities, isolation and current-revision visibility. Fifteen additions define the memory vocabulary, steward role, journey, use cases, lifecycle rules and verification scenarios. The operation lists above are exhaustive; no accepted artifact is removed.

The current publishing and search contracts are the compatibility baseline. New spaces refine a consumer/domain boundary and do not widen existing grants. The proposed API must support space administration, membership, entry publication/status, direct reads, revision reads, paginated listing, filtered search, handoff sealing/receipt, knowledge acceptance/supersession and lifecycle operations. These are capabilities, not final HTTP routes or a database design.

### Product definition drift

The accepted baseline does not provide source-of-record memory, direct entry/history reads, space grants, handoffs or knowledge acceptance. Its broad domain read rule and current-only visibility need explicit extensions for spaces and separately authorized historical reads. This draft proposes those changes; it does not apply or approve them.

<!-- pdac-drift ids="BC-RETRIEVAL,TERM-SCOPE,ACT-PUBLISHER,ACT-READER,BR-ISOLATION,BR-CURRENT-SOURCE" summary="Propose owned memory spaces, explicit history access, handoffs and accepted knowledge lifecycle without changing the accepted baseline" -->

### Impact reviewed

The baseline projection and structural impact review cover the six modified artifacts and their publishing, search, withdrawal, lifecycle, traceability, independence and embedding neighbors. Existing `UC-PUBLISH`, `UC-SEARCH`, `UC-WITHDRAW`, `FR-SOURCE-LIFECYCLE`, `FR-TRACEABLE-SEARCH` and `JRN-FIND-EVIDENCE` remain unchanged: they continue to describe legacy document behavior, and new use cases and requirements define memory behavior. `CON-INDEPENDENCE`, `BR-COMPATIBLE-VECTORS` and `TERM-EMBEDDING-PROFILE` remain constraints on the extension. `QR-RETRIEVAL` keeps its existing search trial thresholds; it is not evidence that memory continuity already works. The baseline citations below record this review.

### Baseline references

The following generated citations pin the baseline artifacts reviewed above. Proposed target text lives under `proposed/` and is not represented as already accepted.

Reviewed baseline artifact `ACT-PUBLISHER`.
<!-- pdac:cite id="ACT-PUBLISHER" digest="sha256:cf587cd7e38da425c2efa6738adc6b2025977469210dff2f88b39572b71ae29c" -->

Reviewed baseline artifact `ACT-READER`.
<!-- pdac:cite id="ACT-READER" digest="sha256:ad6e97f358009d601afa304c6c19ddd1c32c9e85ee8de0b9b1ee69dad7154d48" -->

Reviewed baseline artifact `BC-RETRIEVAL`.
<!-- pdac:cite id="BC-RETRIEVAL" digest="sha256:80ef46c2c352aaabc70c6c8d1cf66d6c5a68a0c2a54e56fc14c46623d4946095" -->

Reviewed baseline artifact `BR-COMPATIBLE-VECTORS`.
<!-- pdac:cite id="BR-COMPATIBLE-VECTORS" digest="sha256:b991795fa4f1d33f16375ba3f64a24098a7285bcd893b701c3ab43f67b805da1" -->

Reviewed baseline artifact `BR-CURRENT-SOURCE`.
<!-- pdac:cite id="BR-CURRENT-SOURCE" digest="sha256:b809774f376afc12c8b6277298c57da625f58961ef76640a9b1323a1025565d6" -->

Reviewed baseline artifact `BR-ISOLATION`.
<!-- pdac:cite id="BR-ISOLATION" digest="sha256:24636074dbea2f96804d2f54fd430fec7b10c9a56613e87c432b444b12516e0b" -->

Reviewed baseline artifact `CON-INDEPENDENCE`.
<!-- pdac:cite id="CON-INDEPENDENCE" digest="sha256:dc18f42c83e7a4be5e9270ad5b8af9849934c9b739ee5211ea419dfa447c52bb" -->

Reviewed baseline artifact `FR-SOURCE-LIFECYCLE`.
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" -->

Reviewed baseline artifact `FR-TRACEABLE-SEARCH`.
<!-- pdac:cite id="FR-TRACEABLE-SEARCH" digest="sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e" -->

Reviewed baseline artifact `JRN-FIND-EVIDENCE`.
<!-- pdac:cite id="JRN-FIND-EVIDENCE" digest="sha256:d4296608787fbe9df78e05f2cb684b7212c01d616a68ce6d57a9d321c5d55eb5" -->

Reviewed baseline artifact `QR-RETRIEVAL`.
<!-- pdac:cite id="QR-RETRIEVAL" digest="sha256:92836d5a1c37027a9a7a86e8fc5c51e94c036a5a4f899723770ba96ffa753e33" -->

Reviewed baseline artifact `TERM-EMBEDDING-PROFILE`.
<!-- pdac:cite id="TERM-EMBEDDING-PROFILE" digest="sha256:8146bb4b688d61f08595e5d02e4500213a85660cd8c8f3aab6d702505ed36c18" -->

Reviewed baseline artifact `TERM-SCOPE`.
<!-- pdac:cite id="TERM-SCOPE" digest="sha256:11cc05e7bab195a9e5e625d71b05286fa515186163b52203eda84d160b5f73be" -->

Reviewed baseline artifact `UC-PUBLISH`.
<!-- pdac:cite id="UC-PUBLISH" digest="sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9" -->

Reviewed baseline artifact `UC-SEARCH`.
<!-- pdac:cite id="UC-SEARCH" digest="sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793" -->

Reviewed baseline artifact `UC-WITHDRAW`.
<!-- pdac:cite id="UC-WITHDRAW" digest="sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9" -->

### Architecture follow-up

Before delivery, resolve the space/domain representation, trusted runtime identity binding, API versioning, direct-read readiness and atomic handoff/lifecycle changes using the repository's installed ArcShape package and [canonical arc42 layout](../../../../architecture/README.md). Review [ADR-0001](../../../../architecture/09-architecture-decisions/ADR-0001-retrieval-boundary.md) for the expanded responsibility; record any structural decision there through the canonical architecture workflow. This draft selects no new service, storage engine, route scheme or identity provider.

## Open Questions

| Decision to confirm before delivery | Proposed starting point | Needed by |
| --- | --- | --- |
| Who manages spaces and approves knowledge in the first consumer? | Explicitly authorized owner or service identity; a human or delegated application can act as steward | Increment 1 for management, increment 3 for approval |
| How are agent, instance and session associations verified? | Trusted backend binding; submitted identifiers alone never grant access | Increment 1 |
| How do spaces coexist with legacy domains and API clients? | Explicit space selection and grants; legacy clients retain exactly their current reach | Increment 1 |
| Which default lifetimes, maximum sizes and retention periods apply? | Owner-approved policy for the pilot; no invented production values or implicit indefinite session storage | Increment 1 minimum policy; increment 4 finer controls |
| How is physical erasure evidenced across backup storage? | A documented operator-owned backup expiry policy and a durable record preventing restoration of withdrawn content | Increment 4 |
| What latency, scale and continuity targets qualify the pilot? | Measure direct reads, complete handoffs and authorized recall with owner-reviewed examples before setting targets | Increment 5 |

Cross-consumer sharing is deferred, not implicitly enabled by shared spaces. Automatic extraction, summarization and expiry recommendations are later product questions, not prerequisites for this proposal.

## Product Acceptance

Walk through the proposed journey and confirm that private session content stays private, recipients retrieve a complete handoff, receipt does not approve its conclusions, accepted knowledge remains distinguishable from proposals, and superseded knowledge cannot silently re-enter ordinary context. Confirm the archive/withdraw/erase distinctions and the increment boundaries. Every added functional and quality requirement includes proposed verification scenarios; none is a claim of executed tests.

Juan approved this Product Change and authorized implementation and integration on 2026-12-22 in the Herd coordination conversation. Production activation and the open retention and backup settings require separate decisions.

## Out of Scope

Implementation, deployment, agent orchestration, prompt assembly, automatic transcript capture, automatic knowledge approval, model training, public/cross-consumer memory, binary attachments, graph traversal, a new UI and retrospective import of conversation history. YAKER does not execute tool calls found in memory. No promise is made to erase context already delivered to an external application or model.
