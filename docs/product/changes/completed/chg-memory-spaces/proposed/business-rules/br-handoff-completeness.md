---
id: BR-HANDOFF-COMPLETENESS
type: business-rule
title: Acknowledge only a complete authorized handoff revision
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-HANDOFF]
---

## Rule

Sealing requires all mandatory sections and an explicit, finite manifest. All required revisions must be ready, retained and readable by every intended recipient. The sender must be authorized to share each included item. Granting access to a handoff never grants access to the sender's other spaces. Unavailable optional references are labelled optional and cannot be counted as required evidence.

At retrieval and receipt, recheck current access, validity and retention of every required item. Return the exact sealed manifest and complete authorized content, with explicit pagination/completeness information when needed. Never substitute semantic top-k results for a manifest or silently omit inaccessible items. A failed check reports incompleteness without disclosing denied content or foreign identifiers.

Receipts bind an authenticated intended recipient to an exact sealed revision. Repeated receipts are idempotent. A later source or permission change can make the handoff unavailable and prevents new receipts; the record of an earlier receipt does not assert continuing availability. Retrieval and acknowledgement execute no pending task or tool call.

## Rationale

A top-ranked excerpt cannot prove that a recipient has the whole work context. A receipt must refer to an exact bounded revision rather than a changing source.

## Examples

A handoff with twelve required entries cannot be called complete after retrieving only the first page. Withdrawing one required entry prevents a new receipt even if an earlier recipient acknowledged the handoff.

## Exceptions

None. Optional evidence is explicitly optional and never satisfies a missing required manifest item.
