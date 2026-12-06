-- The content store (M3 plan, Task 6; ADR 029).
--
-- `lambdaria-server import` writes one version of the lessons (and, when
-- the quiz is there, of the assessment) per import, in one transaction,
-- and marks it active. Two versions are kept, so a rollback finds the
-- previous one. Lessons and outlines are stored whole as JSONB documents:
-- their shape belongs to `lambdaria-shared`, and no query looks inside.
-- Expand-only: new tables, nothing else changes.
-- Never edit this file once merged: the server checks its checksum.

CREATE TABLE content_versions (
    id             BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- SHA-256 of the content tree and of the quiz tree, in hex. A second
    -- import of the same trees matches the active row and writes nothing.
    content_digest TEXT        NOT NULL,
    quiz_digest    TEXT,
    -- False: imported without the quiz, lessons only.
    has_quiz       BOOLEAN     NOT NULL,
    imported_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    active         BOOLEAN     NOT NULL DEFAULT false,
    CHECK (has_quiz = (quiz_digest IS NOT NULL))
);

-- At most one active version.
CREATE UNIQUE INDEX content_versions_one_active ON content_versions (active) WHERE active;

-- One master's lesson view (`shared::lesson::LessonView`) in one language.
CREATE TABLE content_lessons (
    version_id BIGINT NOT NULL REFERENCES content_versions (id) ON DELETE CASCADE,
    master_id  TEXT   NOT NULL,
    lang       TEXT   NOT NULL CHECK (lang IN ('pt', 'en')),
    track      TEXT   NOT NULL,
    -- `<track>/<island>`.
    island     TEXT   NOT NULL,
    view       JSONB  NOT NULL,
    PRIMARY KEY (version_id, master_id, lang)
);

-- The catalog outline (`shared::lesson::Outline`) in one language.
CREATE TABLE content_outline (
    version_id BIGINT NOT NULL REFERENCES content_versions (id) ON DELETE CASCADE,
    lang       TEXT   NOT NULL CHECK (lang IN ('pt', 'en')),
    outline    JSONB  NOT NULL,
    PRIMARY KEY (version_id, lang)
);

-- The private assessment of one master or one boss: keys and texts in
-- every language. The server judges answers with it; it is never served
-- (ADR 004).
CREATE TABLE content_assessment (
    version_id BIGINT NOT NULL REFERENCES content_versions (id) ON DELETE CASCADE,
    kind       TEXT   NOT NULL CHECK (kind IN ('master', 'boss')),
    -- The master id or the boss id.
    item_id    TEXT   NOT NULL,
    doc        JSONB  NOT NULL,
    PRIMARY KEY (version_id, kind, item_id)
);
