-- 0027_issue_comment_question_state.sql
-- A question is a state on one comment, 1:1 with it, with no
-- attributes of its own and no join (`RFC 050` D7, D1): "a second
-- table would be a container invented for a property." The smallest
-- honest shape is this one nullable column, NULL meaning not a
-- question.
--
-- `RFC 050` D4 fixes two of the three values -- "answered" and
-- "withdrawn" -- and leaves the still-open state unnamed. `asked`,
-- not `open`: `issues.status` already uses `'open'`, and D5's whole
-- argument is that a question's state must not be readable as a
-- statement about the work. Two columns both reading `open`, one
-- about an issue and one about a sentence inside it, is the
-- confusion D5 exists to prevent.
--
-- Deliberately NOT stored (D7): who closed the question and when.
-- That would be a second answer to "what happened to this issue",
-- which `RFC 034` §3 already refuses by not widening `issue_events`.
--
-- A nullable `ADD COLUMN` with a `CHECK` is the cheap operation here
-- (0002, 0003, 0005, 0011, 0015, 0016 already do it); only constraint
-- *alteration* is expensive on SQLite, and this adds a column with
-- its own constraint rather than altering an existing one. Identical
-- on all three backends, same as 0026: TEXT, NULL and CHECK (col IN
-- (...)) need no per-backend port.

ALTER TABLE issue_comments
    ADD COLUMN question_state TEXT NULL
        CHECK (question_state IS NULL
               OR question_state IN ('asked', 'answered', 'withdrawn'));
