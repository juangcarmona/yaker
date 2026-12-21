# Roadmap

## Current state — 21 December 2026

YAKER is running on Bastion as a standalone Rust API with PostgreSQL and pgvector. Production and disposable development use separate databases and embedding routes. LiteLLM serves the production BGE-M3 endpoint. Development uses the same model with a separate, larger batch capacity. Telemetry and service availability are visible through the private homelab catalogue.

- Production health and development Swagger answered successfully on 21 December. Swagger and the latest ranking changes are deployed in development. The catalogue and deployment configuration are in `infra.homelab`.
- The [follow-up evaluation](evaluation/qr-retrieval-2026-12-20/follow-up-2026-12-21.md) indexed 37 documents in each of seven configurations. With the Sentra Markdown profile and BGE-M3, identifier search scored 10/10 and semantic paraphrase search scored 4/10. Experimental reranking reached 6/10. The semantic target is 8/10, and the expected passages need owner review.
- The locked build and all 46 engine tests passed before the Swagger path fix. The subsequent image built successfully and Swagger executed a health request through the private ingress. Both search modes were verified via that route.
- [DomusMind's development integration](integrations/domusmind-keycloak.md) now uses Keycloak service tokens with separate writer and reader grants. A synthetic document completed publication, search, replacement and withdrawal through the .NET backend client. Production model capacity, the shared identity deployment and operational recovery still need to be qualified before promoting the new engine to production.

### Next delivery

Review the [expected passages](evaluation/qr-retrieval-2026-12-20/review-questions.md) and preserve the measurements while improving semantic candidate retrieval. With the development Keycloak integration working, agree on the household document workflow and how shared local documents are made available across applications. Use a DomusMind document as the first real publication, search, replacement and withdrawal workflow. Add Spanish questions based on that workflow. Publish the release and its Swagger to production once the retrieval, identity and embedding capacity checks pass.

## First objective

A caller can publish a document and reliably find useful passages in it via the API. It can replace or withdraw the document and verify which revision each result came from. This follows the existing use cases for [publication](product/model/use-cases/uc-publish.md), [search](product/model/use-cases/uc-search.md) and [withdrawal](product/model/use-cases/uc-withdraw.md).

The [20 December trial](evaluation/qr-retrieval-2026-12-20/report.md) indexed 37 documents using BGE-M3. The corrected provisional results are 0/10 for identifier questions in text mode and 5/10 for paraphrases in semantic mode. The service found all 200 returned excerpts in their original sources. The trial also confirmed consumer isolation and withdrawal for the cases exercised. The relevance targets remain 9/10 and 8/10 respectively, using owner-reviewed expected passages ([QR-RETRIEVAL](product/model/requirements/quality/qr-retrieval.md)).

## What Sentra contributes

The following references are from Sentra Platform revision `14bf8c9a0602d9c0d7a897207b069ce9182b148d`, already cited by YAKER's [solution strategy](architecture/04-solution-strategy/README.md).

| Sentra implementation | Application to YAKER |
| --- | --- |
| [TextChunker](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/services/sentra-rag-worker/sentra_rag_worker/services/text_chunker.py) uses profiles for each file type and prefers headings, paragraphs and sentences. Its Markdown profile uses 1,600 characters with 150 overlap. | Compare larger, structurally meaningful passages with the current line-based splitter. Preserve original locations and respect the embedding model's input limit. |
| [Embedding provider](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/core/sentra-rag/sentra_rag/embeddings/sentence_transformers_provider.py) encodes documents and queries using Sentence Transformers. The worker's documented model is BGE-base-en-v1.5. | Keep model configuration explicit. Use the existing BGE-M3 route as the first candidate and compare models only after measuring the effect of passage size. |
| [RAGQueryService](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/core/sentra-rag/sentra_rag/services/rag_service.py) retrieves passages with metadata and a relevance score, then offers separate context formatting for the conversation layer. | Keep the current passage and source API. Consider optional scores and combined search when a caller or the evaluation demonstrates the need. |
| [RAG Worker](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/services/sentra-rag-worker/README.md) handles extraction, indexing, document status and monitoring. | Use the existing asynchronous jobs, status endpoint and telemetry. Recover the extraction and connector experience after proving search with text and Markdown. |

These are implementation precedents. Sentra's historical relevance scores were not available in the material reviewed for this roadmap.

## Work in order

### 1. Make the current evaluation repeatable

- The locked build succeeded on 21 December with an isolated Buildx installation. The resulting image runs the API and Swagger UI.
- The [evaluation script](../scripts/evaluate-retrieval.py) publishes the saved documents, waits for indexing and records all 40 search requests. The [scoring script](../scripts/score-retrieval.py) checks complete expected line ranges. See the [follow-up results](evaluation/qr-retrieval-2026-12-20/follow-up-2026-12-21.md).
- Review the 20 questions and their expected passages with the owner. Preserve the original results if the labels need correction.
- An isolated BGE-M3 endpoint with a physical batch size of 2,048 indexed all 37 documents at each tested passage size. The existing LiteLLM route still uses a physical batch size of 128. Qualify its intended production settings before adopting the larger passage profile there.

Completion means a fresh image can index the saved 37 documents with a recorded configuration and repeat the measurements without production data.

### 2. Improve search relevance

The current engine prioritizes complete identifiers and prefers paragraph and word boundaries when splitting. With BGE-M3 and 1,600-character Markdown passages, text search meets its provisional target with 10/10 identifier hits. Semantic search still needs work. The best reranking experiment reached 6/10 paraphrases, with only 6/10 acceptable passages in its candidate set. Review the expected passages and improve candidate retrieval before adding an extra model to the runtime.

- Compare the current results after the owner reviews the expected passages. Use the 1,600/150 Markdown profile as the candidate for further experiments. Republish into a fresh development database when comparing passage layouts. The current profile rebuild reuses existing passages.
- Evaluate text and semantic search on the same questions after each change. Measure indexing time, failed requests and query latency alongside relevance.
- Add an independently labelled Spanish set once the English comparison is stable. Assess combined ranking or reranking if the separate modes still miss useful passages. Cross-language search and any additional public search mode need a product decision.

Completion means meeting both existing relevance targets, with every excerpt traceable and no unauthorized or withdrawn result. The accepted search contract is [UC-SEARCH](product/model/use-cases/uc-search.md).

### 3. Connect the first application

Use DomusMind as the candidate first publisher and reader. It publishes a text document, waits for indexing, searches and links the displayed passage to its original document. Then update and withdraw that document through the normal application workflow. This also tests the API's error and retry contract. The OpenAPI description and Swagger UI are available from the development service.

The development Keycloak integration proves separate client identities and explicit grants for publication and reading. Qualify the shared homelab issuer before production. Keep the existing consumer/domain access rule ([BR-ISOLATION](product/model/business-rules/br-isolation.md)). Sharing a domain across applications or implementing user-level permissions requires agreement on the intended readership and an explicit product decision. After the first integration, repeat with Herd to demonstrate reuse from a second application ([CON-INDEPENDENCE](product/model/requirements/constraints/con-independence.md)).

### 4. Qualify production operation

Use the existing telemetry and the [Bastion deployment layout](deployment-bastion.md). Check publication lag, search latency during concurrent indexing, failure reporting, rebuilds and restore with withdrawal replay. Establish performance targets from those measurements, including the cost of serving a second application.

Protect the compatibility and visibility guarantees when replacing the embedding model. Evaluate a new index before activation, as required by the [runtime view](architecture/06-runtime-view/README.md).

### 5. Extend ingestion with real consumer needs

Choose PDF or DOCX first based on documents the first application actually needs to publish. Compare Sentra's extraction pipeline and define the reference format for each new source type. Add connector-driven synchronization when a consumer needs it.

Additional formats, automatic synchronization and new search modes are candidates for Product Changes when their requirements have been agreed. A standalone web application has no demonstrated requirement in this roadmap.
