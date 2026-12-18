---
id: CON-INDEPENDENCE
type: constraint
title: Keep applications and embedding providers replaceable
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-EMBEDDING-PROFILE]
---

## Constraint

YAKER must expose a versioned standalone API without consumer-specific types, credentials shared across consumers or dependencies on their repositories. It must obtain embeddings through a configurable OpenAI-compatible API with operator-supplied endpoint, authentication, model and profile settings.

## Rationale

The same retrieval service should serve a support tool and a different client without adopting either client's workflow or requiring a particular model host.

## Consequences

Consumers own prompts and presentation. No Sentra component, provider SDK or gateway such as LiteLLM is required. Changing providers requires a compatibility check, not a consumer API change.

The operator of each deployment chooses the embeddings endpoint and is responsible for the document and query text sent to it. On a home network that is the person who installs YAKER; in a company it is whoever operates that installation.
