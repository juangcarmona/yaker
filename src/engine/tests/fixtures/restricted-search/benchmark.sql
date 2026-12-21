-- Populate one collection for paired measurements through both HTTP routes.
INSERT INTO scopes (consumer, domain) VALUES ('app-a', 'docs');

INSERT INTO index_generations (scope_id, profile, dimensions, state)
SELECT scopes.id, profiles.profile, profiles.dimensions, 'active'
FROM scopes CROSS JOIN embedding_profiles profiles;

INSERT INTO sources (scope_id, source_key)
SELECT scopes.id, 'menu/' || lpad(item::text, 5, '0')
FROM scopes CROSS JOIN generate_series(1, current_setting('fixture.sources')::int) AS item;

INSERT INTO revisions (source_id, revision, media_type, digest, state, source_generation)
SELECT id, 'r1', 'text/plain', 'fixture', 'ready', 0 FROM sources;

UPDATE sources s SET active_revision_id = r.id FROM revisions r WHERE r.source_id = s.id;

INSERT INTO passages (revision_id, ordinal, body, start_line, end_line, start_byte, end_byte)
SELECT r.id, paragraph,
       'Menú ' || s.source_key || '. ' ||
       repeat('El martes hay lentejas guisadas con arroz y verduras de temporada. ', 9),
       paragraph, paragraph, 0, 0
FROM revisions r JOIN sources s ON s.id = r.source_id
CROSS JOIN generate_series(1, 4) AS paragraph;

INSERT INTO passage_vectors (generation_id, passage_id, embedding)
SELECT g.id, p.id, (
    ARRAY[1::real, (p.id % 100)::real] || array_fill(0::real, ARRAY[g.dimensions - 2])
)::vector
FROM passages p CROSS JOIN index_generations g;

ANALYZE;
