-- YAKER initial schema: scoped sources, immutable revisions, index generations and jobs.

CREATE EXTENSION IF NOT EXISTS vector;

-- An embedding profile is immutable: the same ID always means the same model, prefixes and dimensions.
-- The probe vectors are the route's answer to fixed inputs when the profile was first recorded.
CREATE TABLE embedding_profiles (
    profile        text PRIMARY KEY,
    dimensions     integer NOT NULL CHECK (dimensions > 0),
    fingerprint    text NOT NULL,
    probe_document vector,
    probe_query    vector,
    created_at     timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE scopes (
    id         bigserial PRIMARY KEY,
    consumer   text NOT NULL,
    domain     text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (consumer, domain)
);

CREATE TABLE index_generations (
    id           bigserial PRIMARY KEY,
    scope_id     bigint NOT NULL REFERENCES scopes (id),
    profile      text NOT NULL REFERENCES embedding_profiles (profile),
    dimensions   integer NOT NULL CHECK (dimensions > 0),
    state        text NOT NULL CHECK (state IN ('building', 'active', 'retired')),
    created_at   timestamptz NOT NULL DEFAULT now(),
    activated_at timestamptz,
    retired_at   timestamptz
);

CREATE UNIQUE INDEX index_generations_one_active ON index_generations (scope_id) WHERE state = 'active';
CREATE UNIQUE INDEX index_generations_one_building ON index_generations (scope_id) WHERE state = 'building';

-- The generation counter fences late work: every withdrawal advances it.
CREATE TABLE sources (
    id                 bigserial PRIMARY KEY,
    scope_id           bigint NOT NULL REFERENCES scopes (id),
    source_key         text NOT NULL,
    generation         bigint NOT NULL DEFAULT 0,
    active_revision_id bigint,
    UNIQUE (scope_id, source_key)
);

CREATE TABLE revisions (
    id                bigserial PRIMARY KEY,
    source_id         bigint NOT NULL REFERENCES sources (id),
    revision          text NOT NULL,
    media_type        text NOT NULL,
    reference         text,
    content           text,
    digest            text NOT NULL,
    state             text NOT NULL CHECK (state IN ('pending', 'ready', 'failed', 'superseded', 'withdrawn')),
    source_generation bigint NOT NULL,
    created_at        timestamptz NOT NULL DEFAULT now(),
    ready_at          timestamptz,
    hidden_at         timestamptz,
    erased_at         timestamptz,
    UNIQUE (source_id, revision)
);

CREATE INDEX revisions_pending ON revisions (source_id) WHERE state = 'pending';
CREATE INDEX revisions_hidden ON revisions (hidden_at) WHERE erased_at IS NULL AND state IN ('failed', 'superseded', 'withdrawn');

ALTER TABLE sources
    ADD CONSTRAINT sources_active_revision_fk FOREIGN KEY (active_revision_id) REFERENCES revisions (id);

CREATE TABLE operations (
    id                uuid PRIMARY KEY,
    scope_id          bigint NOT NULL REFERENCES scopes (id),
    revision_id       bigint NOT NULL UNIQUE REFERENCES revisions (id),
    state             text NOT NULL CHECK (state IN ('pending', 'ready', 'failed')),
    failure_code      text,
    failure_retryable boolean,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE jobs (
    id            bigserial PRIMARY KEY,
    kind          text NOT NULL CHECK (kind IN ('index_revision', 'build_generation')),
    scope_id      bigint NOT NULL REFERENCES scopes (id),
    revision_id   bigint UNIQUE REFERENCES revisions (id) ON DELETE CASCADE,
    generation_id bigint UNIQUE REFERENCES index_generations (id) ON DELETE CASCADE,
    available_at  timestamptz NOT NULL DEFAULT now(),
    lease_token   uuid,
    lease_until   timestamptz,
    attempts      integer NOT NULL DEFAULT 0,
    CHECK ((kind = 'index_revision') = (revision_id IS NOT NULL)),
    CHECK ((kind = 'build_generation') = (generation_id IS NOT NULL))
);

CREATE INDEX jobs_available ON jobs (available_at, id);

-- Passage text is exactly the original content between start_byte and end_byte.
CREATE TABLE passages (
    id          bigserial PRIMARY KEY,
    revision_id bigint NOT NULL REFERENCES revisions (id) ON DELETE CASCADE,
    ordinal     integer NOT NULL,
    body        text NOT NULL,
    start_line  integer NOT NULL,
    end_line    integer NOT NULL,
    start_byte  integer NOT NULL,
    end_byte    integer NOT NULL,
    lexemes     tsvector GENERATED ALWAYS AS (to_tsvector('simple', body)) STORED,
    UNIQUE (revision_id, ordinal)
);

CREATE INDEX passages_lexemes ON passages USING gin (lexemes);

-- Vectors have no fixed length here; each generation records its own dimensions and every write is checked against them.
CREATE TABLE passage_vectors (
    generation_id bigint NOT NULL REFERENCES index_generations (id) ON DELETE CASCADE,
    passage_id    bigint NOT NULL REFERENCES passages (id) ON DELETE CASCADE,
    embedding     vector NOT NULL,
    PRIMARY KEY (generation_id, passage_id)
);

CREATE INDEX passage_vectors_passage ON passage_vectors (passage_id);
