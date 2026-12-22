---
id: BR-MEMORY-LIFECYCLE
type: business-rule
title: Keep validity, visibility and erasure explicit
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
---

## Rule

Knowledge validity, ordinary visibility and physical retention are independent. Every mutation requires its specific authorization and expected version; a transition in one dimension cannot silently change the others.

## Knowledge validity

Decisions and results start proposed. An authorized approval accepts an exact ready content revision. Accepted content is immutable; revising it produces a proposal that does not inherit approval. An accepted entry can be superseded by an accepted replacement, or invalidated with a reason when no replacement exists. Rejected proposals remain distinguishable from invalidated accepted knowledge. Restoring validity requires a fresh proposal and approval.

Supersession identifies the expected accepted predecessor and ready replacement. Switching their validity is atomic: conflicts, failed publication and retries cannot leave two current accepted replacements or silently remove the predecessor. Supersession relations cannot form cycles. An approval records the authenticated approver, time, reason and supporting references. Acceptance is a recorded authorization decision, not a YAKER guarantee that a claim is true.

## Visibility

Ordinary memory recall includes ready, active, nonexpired notes and handoffs, and only accepted, active, nonexpired decisions/results. Proposals, rejected, superseded, invalidated and archived material require explicit historical/draft selection and the relevant grant. Responses retain their actual status. A known identifier or old revision reference never bypasses visibility checks. Archiving changes visibility without changing validity and may be reversed by an authorized actor while the entry remains retained and otherwise eligible.

## Withdrawal and erasure

Withdrawal immediately denies content retrieval through search, listing, direct revision reads and handoff manifests. Erasure later removes retained text, references and derived indexes under the declared policy. Expiry has the same access effect as withdrawal from its deadline, even when cleanup is delayed. Neither withdrawal nor erasure is reversible through archive/unarchive. A subsequent publication requires a fresh authorized revision and follows normal readiness and approval rules; an erased revision remains unavailable.

Each space has an explicit retention policy, including whether indefinite retention is permitted. An entry may expire earlier but cannot extend its space's deadline. No default production duration is selected by this proposal. Withdrawals, expirations and grant revocations must survive restoration before reads are admitted. Backup expiry is a separate declared operator responsibility.

## Derived content

Copies or summaries published through YAKER retain declared provenance. If a registered source is withdrawn or expires, dependent content, including explicitly shared snapshots, must be blocked before any subsequent retrieval; asynchronous physical cleanup may follow. A live dependency also requires the reader's current source access. A deliberately shared snapshot has independent read permission: its recipient need not be a member of the private source space, and revoking private-space membership alone does not revoke that deliberate sharing. The owner can revoke snapshot-space access or withdraw the source to end the corresponding access.

Superseded or invalidated dependencies mark derived content as needing review and remove it from ordinary recall until an authorized publisher revalidates it. Dependencies include transitive registered derivations. Informational references are not required dependencies. Undeclared copies and content already delivered outside YAKER cannot be recalled by YAKER.

## Audit

Record lifecycle transitions with identities, versions, timestamps, reason and correlation identifiers. Operational telemetry excludes memory bodies, prompts, credentials and sensitive evidence references. Any retained tombstone or audit metadata has its own declared retention policy; physical erasure is not indefinite retention of the original body in an audit record.

## Rationale

Retaining an old conclusion for explanation must not present it as current guidance. Removing it from recall must not be reported as physical erasure.

## Examples

D2 replaces D1, which remains available only through permitted history. An expired session stops answering direct reads while erasure is pending. A superseded decision marks a registered summary for review instead of silently preserving it as current knowledge.

## Exceptions

YAKER cannot enforce withdrawal on undeclared copies or context already delivered outside its boundary. These limitations never exempt content still served by YAKER from the rule.
