# Select architecture views by concern

Use existing repository artifacts. When the target installs ArcShape, consult its package guidance and canonical layout before writing architecture. This reference selects concerns; it does not prescribe replacement directories or templates.

| Concern | Useful view | Questions to answer |
| --- | --- | --- |
| Scope and integration | System context | Who uses the system? Which external systems and trust boundaries matter? |
| Responsibility and ownership | Building blocks or containers | Who owns each behavior and datum? Which dependencies are permitted? |
| Behavior over time | Runtime or sequence | What happens on success, timeout, partial failure, and duplicate delivery? |
| Operation | Deployment | Where do processes run? How do dependencies, credentials, networks, and failure domains relate? |
| Quality | Scenarios and tradeoffs | Under what conditions must a property hold? What evidence supports the expectation? |
| Evolution | Migration and compatibility | How do old and new states coexist? What can be rolled back, and what cannot? |
| Rationale | Decisions, optionally ADRs | Which alternatives were considered, and why was one selected? |

Select only views that resolve a real concern. A local algorithm change may require no system diagram. A queue integration usually needs ownership and failure behavior, even if its technology decision fits in one paragraph.

## Worked example: asynchronous invoice delivery

Constraint: delivery must survive a process restart. The request supplies no duplicate-delivery guarantee or latency target.

A useful proposal identifies the invoice owner, the producer/consumer contract, durable state, retry ownership, and how recovery interacts with invoice state. A runtime view traces a crash after a remote send but before acknowledgment. A deployment view identifies where the worker and durable state run. The proposal states the remaining uncertainty about whether the recipient can accept a stable idempotency key.

Compare this with a synchronous alternative when it is feasible. A broker is justified by requirements and operational tradeoffs, not by the label “event-driven.” Record the selected tradeoff and describe migration and monitoring if replacing an existing path.

An ADR that merely selects a broker leaves the architecture incomplete. A diagram that labels every arrow “uses” also leaves the execution contract unclear. Neither artifact proves recovery behavior; validate it through an appropriate experiment or test.
