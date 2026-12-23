-- Keep exact withdrawals independent of publication receipts and content retention.
CREATE TABLE retired_source_revisions (
    source_id bigint NOT NULL REFERENCES sources (id),
    revision  text NOT NULL,
    PRIMARY KEY (source_id, revision)
);
