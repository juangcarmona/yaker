CREATE TABLE memory_space (
    id uuid PRIMARY KEY,
    consumer text NOT NULL,
    owner_client text NOT NULL,
    purpose text NOT NULL CHECK (purpose IN ('agent', 'instance', 'session')),
    expires_at timestamptz NOT NULL,
    closed boolean NOT NULL DEFAULT false
);

CREATE TABLE memory_entry (
    space_id uuid NOT NULL REFERENCES memory_space(id) ON DELETE CASCADE,
    id uuid NOT NULL,
    revision integer NOT NULL CHECK (revision > 0),
    withdrawn boolean NOT NULL DEFAULT false,
    PRIMARY KEY (space_id, id)
);

CREATE TABLE memory_revision (
    space_id uuid NOT NULL,
    entry_id uuid NOT NULL,
    revision integer NOT NULL,
    body text NOT NULL CHECK (octet_length(body) BETWEEN 1 AND 8192),
    PRIMARY KEY (space_id, entry_id, revision),
    FOREIGN KEY (space_id, entry_id) REFERENCES memory_entry(space_id, id) ON DELETE CASCADE
);

CREATE TABLE memory_handoff (
    space_id uuid NOT NULL REFERENCES memory_space(id) ON DELETE CASCADE,
    id uuid NOT NULL,
    recipient_client text NOT NULL,
    revoked boolean NOT NULL DEFAULT false,
    received_at timestamptz,
    PRIMARY KEY (space_id, id)
);

CREATE TABLE memory_handoff_part (
    space_id uuid NOT NULL,
    handoff_id uuid NOT NULL,
    entry_id uuid NOT NULL,
    revision integer NOT NULL,
    ordinal integer NOT NULL,
    PRIMARY KEY (space_id, handoff_id, ordinal),
    UNIQUE (space_id, handoff_id, entry_id),
    FOREIGN KEY (space_id, handoff_id) REFERENCES memory_handoff(space_id, id) ON DELETE CASCADE,
    FOREIGN KEY (space_id, entry_id, revision) REFERENCES memory_revision(space_id, entry_id, revision)
);
