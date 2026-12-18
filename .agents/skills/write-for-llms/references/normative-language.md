# Normative language

Use the document's declared convention. RFC 2119 defines requirement levels; RFC 8174 clarifies that its special meanings apply to uppercase keywords when that convention is invoked. Ordinary lowercase words still carry meaning in context; uppercase typography alone does not supply missing intent.

| Source meaning | Preserve |
| --- | --- |
| Mandatory action | Obligation, actor, scope, and triggering conditions |
| Prohibited action | Prohibition and all exceptions |
| Recommendation | Ability to depart for a justified reason |
| Permission | Choice; no new obligation |
| Possibility or capability | Possibility or capability, rather than permission |

Do not convert “should” into “MUST” to make a sentence look precise. “May fail” usually describes possibility; “the operator may retry” can grant permission. Ask when the distinction affects the contract and context cannot resolve it.

“Run B only if A succeeds” makes A's success necessary for B. It does not require B whenever A succeeds. “If A succeeds, run B” requires B when A succeeds. Likewise, “not all” and “none” have different meanings. Preserve these logical relationships even when repeating the subject or condition costs more words.

When asked to adopt BCP 14, confirm the intended levels and include the convention in the target document. Preserve existing keywords verbatim during ordinary revision. Report inconsistent levels instead of choosing one silently.

Sources: [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) and [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174).
