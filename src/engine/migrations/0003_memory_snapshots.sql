CREATE TABLE memory_snapshot (
    space_id uuid NOT NULL REFERENCES memory_space(id) ON DELETE CASCADE,
    id uuid NOT NULL,
    expires_at timestamptz NOT NULL,
    PRIMARY KEY (space_id, id)
);

CREATE TABLE memory_snapshot_entry (
    space_id uuid NOT NULL,
    snapshot_id uuid NOT NULL,
    ordinal integer NOT NULL,
    entry_id uuid NOT NULL,
    revision integer NOT NULL,
    PRIMARY KEY (space_id, snapshot_id, ordinal),
    FOREIGN KEY (space_id, snapshot_id) REFERENCES memory_snapshot(space_id, id) ON DELETE CASCADE,
    FOREIGN KEY (space_id, entry_id, revision) REFERENCES memory_revision(space_id, entry_id, revision)
);
