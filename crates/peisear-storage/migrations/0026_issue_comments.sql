-- 0026_issue_comments.sql
-- A conversation on an issue, `RFC 034` ("What changed, who, and
-- never why") §5.1. One table: a comment has an author and a body,
-- nothing else. No `kind` column (§2.4 — no kind ships this round),
-- no `edited_at` (comments are not editable, §4.1), no tombstone (a
-- deleted comment is gone, not withheld — the module that writes
-- this table documents the consequence).
--
-- Deliberately NOT a new `issue_events` row, and NOT a widened
-- `event_type` CHECK on that table (§3): every production read of
-- `issue_events` filters `event_type = 'status_changed'`, so a
-- `'commented'` event would be written for a reader that does not
-- exist yet.

CREATE TABLE issue_comments (
    id         TEXT PRIMARY KEY,
    issue_id   TEXT NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    author_id  TEXT NOT NULL REFERENCES users(id)  ON DELETE CASCADE,
    body       TEXT NOT NULL,
    created_at DATETIME NOT NULL
                 DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);

-- Per-issue read order, `RFC 034` §5.2: oldest first, one query per
-- issue page.
CREATE INDEX idx_issue_comments_issue ON issue_comments(issue_id, created_at);
