-- NULL leaves the source writable. False fences it while journal acknowledgement is pending.
ALTER TABLE sources
    ADD COLUMN retirement_confirmed boolean,
    ADD CONSTRAINT sources_retirement_has_no_active_revision
        CHECK (retirement_confirmed IS NULL OR active_revision_id IS NULL);
