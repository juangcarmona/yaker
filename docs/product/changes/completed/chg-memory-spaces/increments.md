# Memory evolution delivery increments

This is the delivery breakdown for [CHG-MEMORY-SPACES](change.md), which remains a draft. The [proposed artifacts](proposed/journeys/jrn-continue-work.md) are the target behavior; this plan is not evidence of implementation. Operational memory will live in YAKER. These repository documents define that capability.

## Delivery order and release gates

Deliver 1 → 2 → 3 → 4 → 5. Each increment needs a separate reviewable delivery scope, product authorization, applicable architecture decisions and verification evidence. Do not treat this plan as an authorization to implement. No existing engine, migration or deployment is changed here.

Increment 1 already requires safe withdrawal, current authorization and an explicit pilot retention policy. Increment 2 already requires revocation and incomplete-handoff detection. Increment 3 already requires atomic validity transitions and exclusion of derived stale knowledge. Increment 4 expands policy controls and erasure assurance; it must not be used to postpone the access guarantees of earlier releases. Until automatic expiry is available, a space requiring automatic expiry cannot be admitted; an indefinite pilot policy requires explicit owner approval.

| Increment | User-visible outcome | Proposed acceptance anchors |
| --- | --- | --- |
| 1. Private memory | Another session can open the agent's authorized exact context | FR-MEMORY-SPACES: PRIVATE, RESUME, READ, CONFLICT, LEGACY, CLOSE |
| 2. Shared handoffs | A named recipient receives a complete bounded revision | FR-HANDOFF: COMPLETE, INCOMPLETE, REVISE, REVOKE, BOUNDED |
| 3. Accepted knowledge | Ordinary recall distinguishes current approved conclusions from proposals/history | FR-ACCEPTED-KNOWLEDGE: APPROVE, EDIT, SUPERSEDE, HISTORY, RECEIPT |
| 4. Retention and erasure | Expiry, restore and registered dependencies honor the declared policy | FR-MEMORY-RETENTION: EXPIRE, ERASE, RESTORE, DERIVE, RETRY |
| 5. Continuity verification | Missing or stale context is detected independently of service health | QR-MEMORY-CONTINUITY: CANARY, PORTABLE, PRIVACY |

These are references to proposed scenarios, not citations to already accepted requirements. Each delivery increment must identify which portions of the target it completes and which remain unavailable. New kinds or actions cannot appear enabled before their guarantees are delivered.

## 1. Private agent, instance and session memory

### Scope

Implement the space primitive with stable identity, owner, purpose and explicit grants; initially enable agent, instance and session purposes with note entries. Shared membership and handoff/decision/result semantics remain unavailable until their increments. Distinct actions exist even if no user interface exposes all of them.

Support explicit publication of text/Markdown and trusted provenance, expected-version replacement, readiness, direct full entry/revision reads, snapshot listing and single-space filtered text/semantic search. Preserve the existing embedding profile and consumer boundaries. Require no particular agent harness or model. A session can involve several instances, without access inheritance.

Support close/archive/withdraw and current authorization from the first release. Record lifecycle events without bodies. Establish one explicit pilot retention policy, restore denial behavior and cleanup responsibilities before accepting real memory. Do not import old conversation histories or capture raw prompts/tool payloads automatically.

### Demonstration

Two sessions using the same stable agent identity reopen one authorized ready note by exact identifier. A different agent and a sibling instance cannot discover private content through search, listing, history or guessed keys. Restarting with a different model needs no content migration. Concurrent edits preserve expected-version checks. A closed space rejects writes; archive/unarchive preserves eligibility and grants. Existing document clients behave as before.

### Prerequisites and exit

Agree trusted agent/instance/session binding, domain/space mapping, API compatibility, initial quotas and retention policy. Approve the relevant canonical architecture changes. All FR-MEMORY-SPACES scenarios pass, including full pagination and direct reads during an embedding outage. Existing retrieval relevance limitations remain explicit; direct context recovery does not claim semantic search is qualified.

## 2. Shared spaces and handoffs

### Scope

Enable explicit shared membership within one consumer, bounded delegated management and revocation. Enable handoff spaces with sender, intended recipients, mandatory sections, exact finite manifests, sealing, complete direct retrieval and per-recipient revision-bound receipts. Sections can explicitly say that no blocker or pending item exists.

Share via authorized references or explicit provenance-linked snapshots. Never grant the sender's private spaces implicitly. A shared snapshot has its own read permission and source sharing authorization; private-space membership is not required for its recipient. Withdrawal or expiry of the registered source still blocks its snapshots. Live references additionally require current source read access. Access and required dependencies are checked when sealing, reading and acknowledging. A manifest records completeness independent of result limits; paginated reads expose the snapshot and remaining pages.

### Demonstration

Agent A prepares a handoff for B in another session. B retrieves all required content without semantic search and acknowledges the exact sealed revision. A remains the only reader of unrelated private notes. A missing required revision blocks completion; an optional missing reference is labelled. A correction requires new sealing and receipts. Revoking B blocks known references immediately without removing another recipient's eligible access.

### Prerequisites and exit

Increment 1 passes. Agree who can grant sharing and how complete retrieval is reported within payload limits. All FR-HANDOFF scenarios pass. Receipt never runs pending work and is not result approval. Cross-consumer sharing and task scheduling remain unavailable.

## 3. Decisions and accepted results

### Scope

Enable decisions/results purposes and kinds with structured rationale and evidence references. Add proposed, accepted, rejected, superseded and invalidated validity states; keep archive visibility separate. Add exact-revision approval, reason/approver attribution and atomic replacement relations with expected-version checks. Support explicit historical/draft filters under separate permission.

Ordinary recall includes only eligible accepted decisions/results. Editing accepted text creates a proposal while the existing accepted revision remains current. Accepting a replacement and retiring its predecessor is one validity transition. Same-entry revision replacement and replacement by a new entry both name the exact predecessor. Derived registered knowledge whose supporting decision becomes superseded or invalidated needs review before returning to ordinary recall. Revalidation binds current evidence revisions and an authorized actor; it cannot relabel old acceptance onto changed text.

### Demonstration

Publish D1 and R1 as proposals and show that a writer cannot approve without the approval grant. An approver accepts their exact revisions. Accept D2 as D1's replacement, then retrieve D2 through ordinary recall and D1 only through authorized historical selection. A failed or conflicting replacement leaves one current accepted predecessor/successor. Invalidate an accepted result without fabricating a successor. Archive retained accepted content without pretending it was invalidated.

### Prerequisites and exit

Increment 2 passes. Agree the first consumer's approval delegation and the required evidence fields for decisions versus results. All FR-ACCEPTED-KNOWLEDGE scenarios pass, including edit and receipt boundaries. Automatic approval, voting and domain-specific business workflows remain outside scope.

## 4. Expiry, policy controls and physical erasure

### Scope

Expand the initial retention policy to space-specific policies and earlier entry deadlines. Enforce expiry on the read path independently of cleanup scheduling. Add policy inspection, authorized erasure requests and evidence distinguishing withdrawn, expired, physically erased and still present in backups. A new policy cannot silently extend already committed expiry without an explicitly authorized versioned change; a withdrawn or erased revision stays inaccessible.

Cover registered copy/summary dependency chains, including derived text in shared handoffs. Reconcile durable denials and current grants before admitting reads after restore. Preserve minimal tombstones and audit metadata under their own policy. Operator-managed backup expiry must be declared and exercised; YAKER must not claim external backup deletion it cannot verify. Already delivered external copies remain outside its recall guarantee.

### Demonstration

Expire a session while cleanup is stopped; no content path returns it. Withdraw a source with a registered summary chain and verify dependent content cannot leak. Complete physical erasure within the agreed policy, then restore an earlier backup and reconcile withdrawal, expiry and revocation before opening reads. Attempt late publication and unarchive; neither revives the old revision.

### Prerequisites and exit

Earlier increments pass their own withdrawal, dependency and revocation cases. Agree durations, maximum policy bounds, operator backup obligations and audit retention before qualification. All FR-MEMORY-RETENTION scenarios pass. No promise covers undeclared copies or remote model context already supplied by a consumer.

## 5. Operational integrity and model-change continuity

### Scope

Add synthetic write/read/list/handoff probes that compare expected identifiers, revisions, metadata states and receipt records. Distinguish service unavailable, empty authorized context, incomplete transfer and stale context. Correlate lifecycle events without recording memory bodies or sensitive references.

Exercise the full journey with at least two sessions and different model/provider configurations. Compare delivered evidence and statuses first; separately assess whether the recipient correctly understands the decisions and resumes the intended task. Measure direct/list latency, recall relevance, handoff completion and owner effort. Product acceptance thresholds are agreed before the qualification run; this proposal contains no claimed performance result.

### Demonstration

A deliberately missing synthetic record or stale accepted decision triggers a detectable mismatch while process health stays green. A complete handoff yields the same permitted revision set across model configurations. Withdrawn evidence remains unavailable after restore. Event inspection shows correlation identifiers and outcomes, with no prompts, memory text or secrets.

### Prerequisites and exit

The lifecycle journey from increments 1–4 is available. The owner approves English/Spanish examples, expected evidence and latency/load/relevance targets. All QR-MEMORY-CONTINUITY scenarios and the end-to-end journey pass. No finding of byte-level portability is presented as proof of equal model understanding.

## Deferred beyond these increments

Cross-consumer/public sharing, per-entry ACLs inside a space, automatic memory extraction or summarization, automatic promotion to accepted knowledge, replaying tool calls, agent scheduling, historical chat import, attachments, a new UI, arbitrary graph queries and choosing a new embeddings model. A consumer can choose to publish a summary later, but it must declare provenance and follow the same grants and lifecycle as any other entry.
