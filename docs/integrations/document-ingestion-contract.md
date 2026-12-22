# Documents ingestion and evidence

This is a candidate integration contract for DomusMind and Herd. The first slice tests the existing Yaker HTTP contract with synthetic Spanish menu text, a bounded mock embedding provider and disposable PostgreSQL. [Draft Product Change](../product/changes/active/chg-document-ocr-evidence/change.md) · [Proposed ADR-0005](../architecture/09-architecture-decisions/ADR-0005-publisher-document-extraction.md)

## Two kinds of readiness

Yaker accepts UTF-8 text with a source key, exact revision and optional opaque reference. A new publication returns `202` and an operation URL. Repeating an admitted non-retryable failure returns `200` with that operation. An operation is `pending`, `failed` or `ready`. Only `ready` with the matching active revision proves the submitted text is searchable. Restricted search returns eligible current passages with their exact revision and one-based source line range. An empty scope returns an empty result without embedding. Zero hits cannot distinguish missing coverage from a lack of relevant passages. [Restricted search and retirement contract](../architecture/06-runtime-view/restricted-source-search.md)

DomusMind currently extracts content-order lines and a parallel page-number array. Its observer persists the operation's state and leaves transport failures eligible for polling. For the candidate projection, retain safe typed failure details alongside extraction coverage. Check the original file, extraction profile, operation ID and exact revision before recording readiness.

| DomusMind state | Meaning |
| --- | --- |
| `queued` | Local extraction or admission work is due. There is no confirmed matching operation. Keep uncertain admission separately for exact reconciliation. |
| `pending` | A matching operation is admitted and is still processing. |
| `failed` | Extraction or indexing failed. Retain the stage, safe code and retryability. Yaker's `embedding_input_rejected` is non-retryable for that operation. |
| `no_text` | Extraction completed under this profile with zero publishable text. The original can contain readable raster text. |
| `partial` | Exact text is active and known coverage is incomplete, including unresolved table regions. |
| `ready` | Exact text is active and the extraction passed the selected profile's coverage checks. Older indexes without coverage keep that fact unknown. |

Coverage records should carry `profile`, `fileRevision`, `totalPages`, and per-page counts and reasons such as `positioned_text`, `ocr`, `no_text`, `unresolved_layout`, `limit_exceeded` or `failed`. Disabled, withdrawing and deleted are separate exclusion states. Keep reachability and semantic retrieval errors separate from document state. Report readiness only for documents the whole current audience may know about.

A question is **answered** when current evidence supports the specific claim, even with partial coverage. Use **index_not_ready** when pending work, failed indexing or missing coverage could explain the gap. Use **insufficient_evidence** when available passages do not support the answer and **unavailable** when retrieval or composition fails. For example, “Solo hay una parte del documento preparada y no puedo confirmar ese menú.” On a confirmed menu cell say “Según el menú, estaba previsto…”. The menu schedules a meal. Actual consumption requires other evidence.

## Layout-preserving publication

Try positioned PDF glyphs first. On missing regions, a local renderer and Spanish OCR candidate can supply word boxes in page coordinates. Normalize rotation and crop offsets. Require month/year, day, row/column and diet or menu labels to resolve to a common table cell. The extractor should keep the date header, dish box, diet label and text provenance. If a date or variant cannot be linked confidently, mark the region unresolved and leave that claim out of the evidence. Use separate records for diets, even when dates match.

Publish a self-contained line per verified cell or per short dish entry, repeating the full date and diet label when a cell needs multiple lines. A synthetic example is `2040-04-03 | Menú vegetariano | Comida: garbanzos guisados con espinacas`. Keep the original text and page boxes in the publisher's map. Each emitted line maps to the original PDF file revision, one-based page number and source box or boxes. Never infer a page from a retrieval score or a date from adjacent text. Reject out-of-range lines, unmapped spans and citations stale against the current audience, profile, source or file revision. DomusMind rechecks all evidence supplied to Herd before delivering any answer.

A processing profile pins the renderer, OCR language data, geometry rules, normalization and serializer. A profile change produces a fresh publication revision under the same source key. Activate the new page map only for the corresponding ready revision. Exact withdrawal and permanent source retirement still apply. A genuinely new original receives a new source ID.

## Local OCR experiment

Start with synthetic mixed and rotated calendar pages with two diets, a blank or holiday cell, and at least one deliberately ambiguous cell. Score correct date, diet, dish and page together. Verify that uncertain cells abstain and that a valid citation opens the expected page. Compare positioned text, OCR word order and geometry-based serialization. Neither model quality nor retrieval relevance follows from the embedding compatibility test.

Proposed experiment ceilings are one CPU worker, one active OCR page, at most 16 raster pages per job, 200 DPI and 4 megapixels per page, with a 60-second subprocess deadline and 512 MiB memory ceiling. Stop and record the affected pages at the first enforced limit. Qualify the ceilings on synthetic scans before choosing deployment settings. Keep the existing 120-page and 64 KiB text guards until reviewed. Use a pre-provisioned Spanish language pack in a network-denied worker, bounded private scratch space and no external OCR, vision or token spend. Measure CPU time, peak RSS, covered pages, accepted and unresolved cells. No production OCR result is claimed.
