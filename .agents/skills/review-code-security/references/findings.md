# Evidence and findings

Read this guide when deciding whether to report a security finding or when preparing the assessment.

## Establish a concrete path

A source finding needs an attacker capability, a reachable operation, an absent or ineffective protection, and a security consequence. Follow the path through relevant middleware, wrappers, policies, and repository queries. A risky API name alone is insufficient. A custom sanitizer's name alone is also insufficient: inspect what it guarantees in this context.

Distinguish these evidence states:

| State | Meaning |
| --- | --- |
| Reproduced | An isolated test demonstrates the security contract failure under stated conditions. |
| Supported by source | The inspected path establishes the defect; no execution is claimed. |
| Unresolved lead | A plausible path remains incomplete, such as unavailable authorization middleware. |
| Coverage gap | A relevant component or control could not be examined. |

Severity describes impact and realistic preconditions. Confidence describes evidence strength. Keep them separate. Use the project's severity scheme when present; otherwise explain impact plainly. Do not invent CVSS scores or assign a CVE to an original finding. Add a CWE identifier only when the mapping is supported.

## Useful finding format

- Location: file and relevant line or symbol, bound to the reviewed revision.
- Trigger: actor, controllable input, and prerequisites.
- Impact: affected data, privilege, integrity, or availability.
- Evidence: source path or reproduction, including relevant protections and why they fail.
- Confidence and limits: observed behavior, source reasoning, and remaining uncertainty.
- Correction: the smallest change that addresses the cause, plus a useful regression check.

Use one finding for one root cause unless separate consequences need distinct action. Keep enough detail to verify the issue without exposing credentials or unnecessary sensitive records.

## Example: invoice access

Suppose authenticated users may read only their own invoices within their tenant. A handler looks up an invoice using an identifier supplied in the URL. Authentication runs before the handler, but neither the query nor another inspected policy checks ownership or tenant.

An authenticated user can request another user's known invoice identifier and receive its contents. This is a source-supported authorization finding. An isolated request with two identities can reproduce it. Successful authentication does not establish permission to that object. If a global query filter is unavailable for inspection, report that uncertainty before asserting the complete path.

A regression check should retain owner access and reject another owner and another tenant. The test should also cover missing authentication and absent records. Mocked identity tests cover the handler contract; they do not prove token validation or deployed middleware wiring.

Conversely, an SQL parameter that contains quotes is not an injection finding when the inspected driver binds it as data. A dependency advisory identifies affected versions; execution reachability needs separate evidence. A scanner reporting no alerts does not settle either question.

## Filesystem boundaries

Calculate traversal examples from the actual base directory: from `/srv/exports/acme`, `../other/file` reaches the sibling tenant, while `../../other/file` reaches `/srv/other/file`. A raw string prefix also accepts sibling names such as `acme-private`; compare resolved path components or use a rooted access primitive. Resolution can expose symlink escapes, but a separate resolve/check/read sequence can race if an attacker can replace path components between the check and open. State that precondition; do not claim a race from an immutable filesystem or present a containment check as a universal fix.
