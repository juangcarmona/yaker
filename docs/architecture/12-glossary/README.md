---
title: Glossary
arc42-section: "12"
description: Domain and architecture terminology used in this documentation.
---

# 12. Glossary

| Term | Definition |
| ---- | ---------- |
| [Collection scope](../../product/changes/active/chg-initial/proposed/domain/terms/term-scope.md) | The authorization boundary used by storage, jobs and searches. |
| [Embedding profile](../../product/changes/active/chg-initial/proposed/domain/terms/term-embedding-profile.md) | The encoding identity checked alongside the dimension count. |
| Index generation | One complete or staged set of vectors for a scope and profile. Only the active generation serves queries. |
| Source generation | A counter that prevents stale work from changing visibility after a new publication or withdrawal. |
| Revision | The publisher's immutable label for one version of a source. It does not identify an embedding model. |
| Watermark | A position in the ordered record of changes for a scope. A rebuild uses it to catch up before a switch. |
