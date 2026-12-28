use super::*;
use crate::StorageError;

/// Unwraps the `MessageKey` out of a `StorageError::Validation`,
/// panicking with the actual value otherwise -- so a validation that
/// translates to the wrong `StorageError` variant fails loudly rather
/// than comparing `None == None`. Same helper `postgres_tests.rs` has,
/// kept separate rather than shared: nothing in that file is reachable
/// under `mariadb` (`dialect.rs`'s own doc comment on
/// [`super::mariadb_tests`]'s module declaration).
fn validation_key(e: StorageError) -> peisear_i18n::MessageKey {
    let StorageError::Validation(key) = e else {
        panic!("expected StorageError::Validation, got {e:?}");
    };
    key
}

/// `OWN-001` (`RFC 048 §5.2`): a fresh, uniquely-named, migrated
/// MariaDB database per test, the same fixture `postgres_tests.rs`'s
/// own twin now uses (and the same one `issue_comments.rs:165-169`
/// and three other modules in this crate already used). `MIG-001`'s
/// once-guard (`static MIGRATED: tokio::sync::OnceCell<()>`) is
/// deleted -- `sqlx`'s migration lock being inert against MariaDB
/// (`RFC 045 §4.2`) no longer matters once no two tests ever share a
/// database to race over. **Standing bound, `RFC 048 §2.1`**: no
/// MariaDB test may share a database with another, now or in any
/// test added later -- `GET_LOCK` is inert here the same way the
/// migration lock was, so a shared MariaDB database can never be
/// made safe the way PostgreSQL's real `pg_advisory_lock` makes
/// `con005_transaction_seam_tests.rs`'s eight unguarded migrators
/// safe.
///
/// Returns the `TestDatabase` alongside the `Pool` -- the caller must
/// keep it in scope for the test's whole body. Since `CLN-001`,
/// `TestDatabase::drop` really drops the database, synchronously,
/// the moment the binding goes out of scope; `let (pool, _) = ...`
/// would drop it *before the test body runs* rather than merely leak
/// it. Name the binding `_db`, never `_`.
async fn migrated_pool() -> (Pool, crate::pool::TestDatabase) {
    let test_database = crate::pool::connect_isolated_test_database().await;
    let pool = test_database.pool().clone();
    (pool, test_database)
}

/// `MDB-001`: eleven triggers, measured against a live, migrated
/// database rather than assumed from the migration files -- the same
/// discipline `DIA-001`/`PG-003` already applied to the other two
/// backends. **No `tgisinternal`-equivalent filter needed**
/// (`live_trigger_sqlstates_mariadb`'s own doc comment states why):
/// MariaDB implements foreign-key cascades as a core engine feature,
/// not a trigger, so `information_schema.TRIGGERS` on this schema
/// holds only the eleven this project's own migrations create.
#[tokio::test]
async fn eleven_triggers_exist_in_this_schema() {
    let (pool, _db) = migrated_pool().await;
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA = DATABASE()",
    )
    .fetch_one(&pool)
    .await
    .expect("read information_schema.TRIGGERS");
    assert_eq!(
        count, 11,
        "expected the same eleven triggers SQLite/PostgreSQL carry"
    );
}

/// `MDB-001`'s own both-directions guard, run against the real
/// database: the live `SQLSTATE`s found and the real registry agree,
/// both ways.
#[tokio::test]
async fn the_live_sqlstates_and_the_real_registry_agree_both_ways() {
    let (pool, _db) = migrated_pool().await;
    let codes = live_trigger_sqlstates_mariadb(&pool).await;
    assert!(
        !codes.is_empty(),
        "found no SQLSTATEs at all -- the marker or ACTION_STATEMENT's own shape has drifted"
    );
    let a = every_sqlstate_is_known_mariadb(&codes, TRIGGER_ERROR_CODES_MARIADB);
    assert!(a.is_empty(), "direction 1: {a:?}");
    let b =
        every_known_sqlstate_appears_in_a_live_trigger_mariadb(&codes, TRIGGER_ERROR_CODES_MARIADB);
    assert!(b.is_empty(), "direction 2: {b:?}");
}

/// Plant 1: a `SQLSTATE` nothing in the registry knows. Planted on
/// the live codes, not a committed file edit -- same shape as
/// `postgres_tests.rs`'s own direction-1 plant.
#[tokio::test]
async fn direction_1_catches_a_sqlstate_with_no_known_registry_entry() {
    let (pool, _db) = migrated_pool().await;
    let mut codes = live_trigger_sqlstates_mariadb(&pool).await;
    codes.push("ZZ999".to_string());
    let v = every_sqlstate_is_known_mariadb(&codes, TRIGGER_ERROR_CODES_MARIADB);
    assert!(v.iter().any(|m| m.contains("ZZ999")), "got {v:?}");
}

/// Plant 2: remove a code the translation knows, planted on the
/// `known` side rather than edited into the migration -- the removed
/// code is still raised live, so direction 1 now calls it unknown.
#[tokio::test]
async fn direction_1_catches_a_known_code_removed_from_the_registry() {
    let (pool, _db) = migrated_pool().await;
    let codes = live_trigger_sqlstates_mariadb(&pool).await;
    let shrunk: Vec<(&str, peisear_i18n::MessageKey)> = TRIGGER_ERROR_CODES_MARIADB
        .iter()
        .filter(|(c, _)| *c != "PE003")
        .cloned()
        .collect();
    let v = every_sqlstate_is_known_mariadb(&codes, &shrunk);
    assert!(v.iter().any(|m| m.contains("PE003")), "got {v:?}");
}

/// Direction 2: a code the registry lists that no live trigger raises
/// at all -- dead rather than mismatched.
#[tokio::test]
async fn direction_2_catches_a_known_code_no_live_trigger_raises() {
    let (pool, _db) = migrated_pool().await;
    let codes = live_trigger_sqlstates_mariadb(&pool).await;
    let mut widened: Vec<(&str, peisear_i18n::MessageKey)> = TRIGGER_ERROR_CODES_MARIADB.to_vec();
    widened.push((
        "ZZ998",
        peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
    ));
    let v = every_known_sqlstate_appears_in_a_live_trigger_mariadb(&codes, &widened);
    assert!(v.iter().any(|m| m.contains("ZZ998")), "got {v:?}");
}

async fn seed_one_issue(pool: &Pool, issue_id: &str) {
    sqlx::query(
        "INSERT IGNORE INTO users (id, email, password_hash, display_name) \
         VALUES ('u', 'u@example.test', 'x', 'U')",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT IGNORE INTO projects (id, owner_id, name) VALUES ('p', 'u', 'P')")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(&format!(
        "INSERT INTO issues (id, project_id, author_id, title, status) \
         VALUES ('{issue_id}', 'p', 'u', 'T', 'open')"
    ))
    .execute(pool)
    .await
    .unwrap();
}

/// "The same operation, rejected on both backends, producing the
/// same `MessageKey`" -- `PG-003` §3's own framing, now a third
/// backend. Same scenario, same assertion, the other pool.
#[tokio::test]
async fn translate_trigger_error_maps_a_real_self_parent_violation() {
    let (pool, _db) = migrated_pool().await;
    seed_one_issue(&pool, "i-self-parent").await;

    let err = sqlx::query(
        "UPDATE issues SET parent_issue_id = 'i-self-parent' WHERE id = 'i-self-parent'",
    )
    .execute(&pool)
    .await
    .expect_err("self-parent must be rejected");
    let translated = translate_trigger_error(err);
    let StorageError::Validation(key) = translated else {
        panic!("expected StorageError::Validation, got {translated:?}");
    };
    assert_eq!(key, peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage);
}

/// The remaining four validations, each fired for real and asserted
/// on `MessageKey` -- same shape as `postgres_tests.rs`'s own
/// equivalent, now against a real MariaDB server.
#[tokio::test]
async fn translate_trigger_error_maps_all_four_remaining_validations() {
    let (pool, _db) = migrated_pool().await;

    // E_SUB_ISSUE_DEPTH: a sub-issue of a sub-issue.
    seed_one_issue(&pool, "i-parent-1").await;
    sqlx::query(
        "INSERT INTO issues (id, project_id, author_id, title, status, parent_issue_id) \
         VALUES ('i-child-1', 'p', 'u', 'T', 'open', 'i-parent-1')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let err = sqlx::query(
        "INSERT INTO issues (id, project_id, author_id, title, status, parent_issue_id) \
         VALUES ('i-grandchild-1', 'p', 'u', 'T', 'open', 'i-child-1')",
    )
    .execute(&pool)
    .await
    .expect_err("a sub-issue of a sub-issue must be rejected");
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::SubIssueCannotHaveSubIssueMessage
    );

    // E_SUB_ISSUE_PROJECT_MISMATCH: parent in a different project.
    sqlx::query("INSERT INTO projects (id, owner_id, name) VALUES ('p2', 'u', 'P2')")
        .execute(&pool)
        .await
        .unwrap();
    let err = sqlx::query(
        "INSERT INTO issues (id, project_id, author_id, title, status, parent_issue_id) \
         VALUES ('i-cross-project', 'p2', 'u', 'T', 'open', 'i-parent-1')",
    )
    .execute(&pool)
    .await
    .expect_err("a cross-project parent must be rejected");
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::SubIssueMustShareProjectMessage
    );

    // E_ISSUE_DEMOTE_HAS_SUBISSUES: demoting a parent that has children.
    sqlx::query(
        "INSERT INTO issues (id, project_id, author_id, title, status) \
         VALUES ('i-other-top', 'p', 'u', 'T', 'open')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let err =
        sqlx::query("UPDATE issues SET parent_issue_id = 'i-other-top' WHERE id = 'i-parent-1'")
            .execute(&pool)
            .await
            .expect_err("demoting an issue with children must be rejected");
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::CannotDemoteIssueWithSubIssuesMessage
    );

    // E_ISSUE_PLANNED_DATE_ORDER: end before start.
    seed_one_issue(&pool, "i-dates").await;
    let err = sqlx::query(
        "UPDATE issues SET planned_start_at = '2026-01-02', planned_end_at = '2026-01-01' \
         WHERE id = 'i-dates'",
    )
    .execute(&pool)
    .await
    .expect_err("end before start must be rejected");
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::IssuePlannedEndBeforeStartMessage
    );
}

/// `0021`'s own doc comment, demonstrated on this backend too:
/// `NOW(6)` advances between two statements in the same transaction
/// -- measured directly before this round trusted it as the
/// load-bearing property behind `NFR-CONC-001`'s own millisecond-
/// precision bump trigger (`BEFORE UPDATE ... SET NEW.updated_at =
/// NOW(6)`); a frozen-per-transaction clock (`CURRENT_TIMESTAMP`
/// style) would have made this test's own two updates indistinguishable.
#[tokio::test]
async fn two_writes_in_one_mariadb_transaction_still_advance_the_lock_token() {
    let (pool, _db) = migrated_pool().await;
    seed_one_issue(&pool, "i-token").await;

    let mut tx = pool.begin().await.expect("begin");
    sqlx::query("UPDATE issues SET title = 'T1' WHERE id = 'i-token'")
        .execute(&mut *tx)
        .await
        .unwrap();
    let first: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT updated_at FROM issues WHERE id = 'i-token'")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    sqlx::query("UPDATE issues SET title = 'T2' WHERE id = 'i-token'")
        .execute(&mut *tx)
        .await
        .unwrap();
    let second: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT updated_at FROM issues WHERE id = 'i-token'")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    tx.commit().await.expect("commit");

    assert_ne!(
        first, second,
        "two writes to the same row in one transaction must not share a lock token"
    );
}

/// `MDB-006` `§2` item 3: the control `RFC 028` `§2.4` lacked, and the
/// defect `MDB-004`'s own Finding F found by accident. Before `0025`,
/// MariaDB's `BEFORE UPDATE OF <col_list>` fired only when one of the
/// named columns was the *first* assignment in the `SET` list --
/// `title` assigned before `parent_issue_id` made this trigger silent,
/// measured directly against a real server. `0025` drops the `OF`
/// clause; this is the regression test that keeps it dropped.
#[tokio::test]
async fn self_parent_is_refused_even_when_it_is_not_the_first_assignment() {
    let (pool, _db) = migrated_pool().await;
    seed_one_issue(&pool, "i-not-first").await;

    let err = sqlx::query(
        "UPDATE issues SET title = 'z', parent_issue_id = 'i-not-first' WHERE id = 'i-not-first'",
    )
    .execute(&pool)
    .await
    .expect_err("self-parent must be rejected even with title assigned first");
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage
    );
}

/// `MDB-006` `§2` item 3, the second of the two triggers the handoff
/// names -- `issues_planned_range_check_update`, the one `MDB-004`'s
/// own Finding F actually found (`issues::update_guarded` always
/// writes the planned pair last among eight columns, so this exact
/// shape is what production always does).
#[tokio::test]
async fn planned_range_is_refused_even_when_it_is_not_the_first_assignment() {
    let (pool, _db) = migrated_pool().await;
    seed_one_issue(&pool, "i-dates-not-first").await;

    let err = sqlx::query(
        "UPDATE issues SET title = 'z', planned_start_at = '2026-01-02', \
         planned_end_at = '2026-01-01' WHERE id = 'i-dates-not-first'",
    )
    .execute(&pool)
    .await
    .expect_err("end before start must be rejected even with title assigned first");
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::IssuePlannedEndBeforeStartMessage
    );
}

/// `MDB-007` `§2` item 4, pinning the consequence `migration_drift`'s
/// own `MARIADB_ONLY` comment names but does not test: dropping
/// `prevent_sub_issue_nesting_update`'s `OF parent_issue_id` clause
/// (`0025`, `MDB-006`) makes it fire on *every* update to `issues`,
/// not only one that assigns `parent_issue_id`. A move that changes
/// only `project_id` -- `parent_issue_id` untouched, still pointing
/// at a parent now in a different project -- never used to run this
/// trigger's body at all on this backend, the same as it still does
/// not on SQLite or PostgreSQL today; now it does, and
/// `SubIssueMustShareProjectMessage`'s own check refuses the move.
/// Pinned here, not fixed: `MDB-007` `§4` names this divergence as
/// out of scope, measured and accepted rather than chased.
#[tokio::test]
async fn moving_a_sub_issue_alone_to_another_project_is_refused_on_this_backend() {
    let (pool, _db) = migrated_pool().await;
    seed_one_issue(&pool, "i-move-parent").await;
    sqlx::query(
        "INSERT INTO issues (id, project_id, author_id, title, status, parent_issue_id) \
         VALUES ('i-move-child', 'p', 'u', 'T', 'open', 'i-move-parent')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO projects (id, owner_id, name) VALUES ('p-move-target', 'u', 'P2')")
        .execute(&pool)
        .await
        .unwrap();

    let err =
        sqlx::query("UPDATE issues SET project_id = 'p-move-target' WHERE id = 'i-move-child'")
            .execute(&pool)
            .await
            .expect_err(
                "a sub-issue moved alone to another project must be rejected on this backend",
            );
    assert_eq!(
        validation_key(translate_trigger_error(err)),
        peisear_i18n::MessageKey::SubIssueMustShareProjectMessage
    );
}

/// `TRIGGER_ERROR_CODES_MARIADB`'s own `MessageKey`s, in order, equal
/// the one shared list every backend's own table is checked against.
/// No database needed -- plain data, same as the other two backends'
/// own equivalent.
#[test]
fn trigger_error_codes_mariadb_match_the_shared_validation_list() {
    assert!(message_keys_match_the_shared_list(
        TRIGGER_ERROR_CODES_MARIADB
    ));
}

/// A sixth entry added to this table alone, with no matching entry in
/// the shared list, must be caught -- same instruction as
/// `postgres_tests.rs`'s own equivalent: seen to fail, not just
/// written.
#[test]
fn a_sixth_entry_added_to_only_this_table_is_caught() {
    let mut widened = TRIGGER_ERROR_CODES_MARIADB.to_vec();
    widened.push((
        "ZZ997",
        peisear_i18n::MessageKey::IssueCannotBeOwnParentMessage,
    ));
    assert!(!message_keys_match_the_shared_list(&widened));
}

/// `MDB-001`: [`sql`]'s own parser on this backend -- strips digits
/// after a bare `?` rather than renumbering (MariaDB has no numbered
/// placeholder to renumber into), and mechanically rewrites `BIGINT`
/// to `SIGNED` outside string literals and comments. Exercised
/// without a server, same as the other two backends' own parser
/// tests.
#[test]
fn a_numbered_mark_is_stripped_to_a_bare_placeholder() {
    assert_eq!(sql("WHERE id = ?1 AND x = ?2"), "WHERE id = ? AND x = ?");
}

#[test]
fn bare_placeholders_are_left_untouched() {
    assert_eq!(sql("VALUES (?, ?, ?)"), "VALUES (?, ?, ?)");
}

#[test]
fn a_query_with_no_placeholder_at_all_is_returned_unchanged() {
    assert_eq!(sql("SELECT 1"), "SELECT 1");
}

#[test]
fn an_unchanged_query_borrows_rather_than_allocates() {
    assert!(matches!(sql("SELECT 1"), std::borrow::Cow::Borrowed(_)));
}

#[test]
fn a_rewritten_query_is_owned() {
    assert!(matches!(sql("?1"), std::borrow::Cow::Owned(_)));
}

/// A `--` line comment containing a `?` must not have its own digits
/// stripped as though it were a numbered mark, and `BIGINT` inside one
/// must not be rewritten either -- the same two markers this parser
/// must leave alone inside a comment, both exercised at once.
#[test]
fn a_question_mark_and_bigint_inside_a_line_comment_are_left_alone() {
    assert_eq!(
        sql("-- BIGINT, what status did this start in?1\nWHERE id = ?1"),
        "-- BIGINT, what status did this start in?1\nWHERE id = ?"
    );
}

/// A string literal's own digits and `BIGINT` text must not be
/// touched either.
#[test]
fn a_question_mark_and_bigint_inside_a_string_literal_are_left_alone() {
    assert_eq!(
        sql("WHERE note = 'cast as BIGINT?1' AND id = ?1"),
        "WHERE note = 'cast as BIGINT?1' AND id = ?"
    );
}

/// An escaped `''` inside a string literal must not be read as the
/// literal's own closing quote.
#[test]
fn an_escaped_quote_inside_a_string_literal_does_not_end_it_early() {
    assert_eq!(
        sql("WHERE note = 'it''s a trap?1 ?1' AND id = ?2"),
        "WHERE note = 'it''s a trap?1 ?1' AND id = ?"
    );
}

/// `BIGINT` outside any string or comment is rewritten to `SIGNED`,
/// the cast target MariaDB's own `CAST` actually accepts.
#[test]
fn bigint_outside_a_string_or_comment_becomes_signed() {
    assert_eq!(sql("CAST(x AS BIGINT)"), "CAST(x AS SIGNED)");
}

/// `MDB-001`: MariaDB's own [`stale_guard`] is plain equality, folding
/// the null-check into `COALESCE` the same as PostgreSQL's -- `n` is
/// accepted but unused, since this backend's placeholder is always a
/// bare `?`.
#[test]
fn stale_guard_is_plain_equality_on_mariadb() {
    assert_eq!(stale_guard(6), "updated_at = COALESCE(?, updated_at)");
}

/// `MDB-001`: `NOW() - INTERVAL ? DAY`, bound a plain integer day
/// count (not a cast string, unlike SQLite's `datetime('now', ?)` or
/// PostgreSQL's `now() + $N::interval`) -- against known-age
/// timestamps on both sides of a 7-day window, the same shape
/// `postgres_tests.rs`'s own equivalent proves for its own syntax.
#[tokio::test]
async fn a_relative_time_filter_matches_sqlites_own_window() {
    let (pool, _db) = migrated_pool().await;

    let within: bool = sqlx::query_scalar("SELECT (? >= NOW() - INTERVAL ? DAY)")
        .bind(chrono::Utc::now() - chrono::Duration::days(3))
        .bind(7)
        .fetch_one(&pool)
        .await
        .expect("query");
    assert!(
        within,
        "a timestamp 3 days old must be inside a 7-day window"
    );

    let outside: bool = sqlx::query_scalar("SELECT (? >= NOW() - INTERVAL ? DAY)")
        .bind(chrono::Utc::now() - chrono::Duration::days(10))
        .bind(7)
        .fetch_one(&pool)
        .await
        .expect("query");
    assert!(
        !outside,
        "a timestamp 10 days old must be outside a 7-day window"
    );
}

/// `MDB-001`: `CAST(DATE(x) AS CHAR)`, against SQLite's `DATE(x)` and
/// PostgreSQL's `x::date::text` -- all three must render `YYYY-MM-DD`
/// for `user_burnout::cognitive_switching_for_user`'s own `GROUP BY
/// day` to mean the same thing on every backend. `DATE(x)` alone
/// decodes as MariaDB's own `DATE` type, not text -- confirmed
/// directly that `sqlx` refuses a bare `String` decode of it, the
/// same refusal measured for a `DATETIME` column at every other site
/// this round's own comments name.
#[tokio::test]
async fn date_cast_to_text_matches_sqlites_date_function() {
    use chrono::TimeZone;

    let (pool, _db) = migrated_pool().await;
    let ts = chrono::Utc.with_ymd_and_hms(2026, 3, 7, 23, 59, 0).unwrap();
    let day: String = sqlx::query_scalar("SELECT CAST(DATE(?) AS CHAR)")
        .bind(ts)
        .fetch_one(&pool)
        .await
        .expect("query");
    assert_eq!(day, "2026-03-07");
}

/// `sprints::capture_record`'s own `ON DUPLICATE KEY UPDATE` names
/// `captured_at = NOW(6)` explicitly in its update list -- without
/// it, a second capture would leave the first capture's `captured_at`
/// untouched, since MariaDB's `ON DUPLICATE KEY UPDATE` only touches
/// columns its own list names. Same shape as
/// `postgres_tests.rs`'s own equivalent for `ON CONFLICT ... DO
/// UPDATE`.
#[tokio::test]
async fn recapturing_a_sprint_record_still_bumps_captured_at() {
    let (pool, _db) = migrated_pool().await;
    let user_id = uuid::Uuid::new_v4().to_string();
    crate::users::insert(
        &pool,
        &user_id,
        &format!("{user_id}@example.test"),
        "not-a-real-hash",
        "MDB-001 Recapture Tester",
    )
    .await
    .expect("insert user");
    let team_id = crate::teams::insert(
        &pool,
        "MDB-001 recapture team",
        &format!("mdb-001-recapture-{user_id}"),
        None,
        &user_id,
    )
    .await
    .expect("insert team");
    let sprint_id = crate::sprints::insert(
        &pool,
        &team_id,
        "MDB-001 recapture sprint",
        None,
        chrono::Utc::now().date_naive(),
        chrono::Utc::now().date_naive(),
    )
    .await
    .expect("insert sprint");

    let mut tx = pool.begin().await.expect("begin");
    crate::sprints::capture_record(&mut tx, &sprint_id)
        .await
        .expect("first capture");
    tx.commit().await.expect("commit");

    let first: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT captured_at FROM sprint_records WHERE sprint_id = ?")
            .bind(&sprint_id)
            .fetch_one(&pool)
            .await
            .expect("read first captured_at");

    let mut tx = pool.begin().await.expect("begin");
    crate::sprints::capture_record(&mut tx, &sprint_id)
        .await
        .expect("second capture");
    tx.commit().await.expect("commit");

    let second: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT captured_at FROM sprint_records WHERE sprint_id = ?")
            .bind(&sprint_id)
            .fetch_one(&pool)
            .await
            .expect("read second captured_at");

    assert!(
        second > first,
        "a second capture must bump captured_at forward, got first={first:?} second={second:?}"
    );
}

/// No column in this crate's schema carries a MariaDB integer type
/// narrower than `bigint` -- same invariant `CON-006` named for
/// PostgreSQL (`no_column_in_this_schemas_own_tables_is_narrower_than_eight_bytes`),
/// read from the live, migrated server. `data_type IN ('int',
/// 'smallint', 'tinyint', 'mediumint')`: MariaDB's own integer types
/// narrower than `bigint`, confirmed against this server's own
/// `information_schema.columns` vocabulary before trusting the
/// predicate. **Excludes `_sqlx_migrations`** -- `sqlx`'s own
/// bookkeeping table, found carrying a narrow `success` column the
/// first time this test ran: not this crate's own schema, and not a
/// column this crate's Rust layer ever reads into `i64`.
#[tokio::test]
async fn no_column_in_this_schemas_own_tables_is_narrower_than_eight_bytes() {
    let (pool, _db) = migrated_pool().await;
    let offenders: Vec<(String, String)> = sqlx::query_as(
        "SELECT TABLE_NAME, COLUMN_NAME FROM information_schema.columns \
         WHERE TABLE_SCHEMA = DATABASE() \
           AND TABLE_NAME != '_sqlx_migrations' \
           AND DATA_TYPE IN ('int', 'smallint', 'tinyint', 'mediumint') \
         ORDER BY TABLE_NAME, COLUMN_NAME",
    )
    .fetch_all(&pool)
    .await
    .expect("read information_schema.columns");
    assert!(
        offenders.is_empty(),
        "found column(s) narrower than MariaDB's 8-byte `bigint`, where this crate's own Rust \
         layer binds every integer column as `i64`: {offenders:?}"
    );
}

/// `project_health::for_project`'s own MariaDB `wip_violators` body
/// restructures the comparison into an outer `WHERE` against a named
/// derived table, since MariaDB's `HAVING` does not resolve
/// `u.wip_limit` as functionally dependent on grouped `u.id` the way
/// SQLite/PostgreSQL do (`ERROR 1054`, confirmed directly). Same two
/// users, same shape as `postgres_tests.rs`'s own
/// `wip_violators_counts_a_user_over_their_effective_limit_but_not_one_at_it`:
/// one over their limit (violating), one exactly at it (not).
#[tokio::test]
async fn wip_violators_counts_a_user_over_their_effective_limit_but_not_one_at_it() {
    let (pool, _db) = migrated_pool().await;

    let over_id = uuid::Uuid::new_v4().to_string();
    crate::users::insert(
        &pool,
        &over_id,
        &format!("{over_id}@example.test"),
        "x",
        "Over",
    )
    .await
    .expect("seed over-limit user");
    crate::users::set_wip_limit(&pool, &over_id, Some(1))
        .await
        .expect("set over-limit user's wip_limit");

    let at_limit_id = uuid::Uuid::new_v4().to_string();
    crate::users::insert(
        &pool,
        &at_limit_id,
        &format!("{at_limit_id}@example.test"),
        "x",
        "AtLimit",
    )
    .await
    .expect("seed at-limit user");
    crate::users::set_wip_limit(&pool, &at_limit_id, Some(2))
        .await
        .expect("set at-limit user's wip_limit");

    let project_id = uuid::Uuid::new_v4().to_string();
    crate::projects::insert(&pool, &project_id, &over_id, "Project", "", None)
        .await
        .expect("seed project");

    for (owner, n) in [(&over_id, 2), (&at_limit_id, 2)] {
        for i in 0..n {
            let issue_id = uuid::Uuid::new_v4().to_string();
            crate::issues::insert(
                &pool,
                &issue_id,
                &project_id,
                owner,
                crate::issues::IssueFields {
                    title: &format!("Issue {i} for {owner}"),
                    description: "",
                    status: peisear_core::IssueStatus::InProgress,
                    priority: peisear_core::Priority::Medium,
                    effort: None,
                    assignee_id: Some(owner),
                    planned_start_at: None,
                    planned_end_at: None,
                },
            )
            .await
            .expect("seed in-progress issue");
        }
    }

    let raw = crate::project_health::for_project(&pool, &project_id)
        .await
        .expect(
            "for_project must not fail to decode wip_violators -- this is the HAVING query \
             MDB-001 restructures for this backend",
        );
    assert_eq!(
        raw.wip_violators, 1,
        "exactly one user (two in_progress issues against a limit of one) must count; the \
         user at their limit (two against two) must not"
    );
}

/// `MDB-001` `§9` item 3b: every table an `ON CONFLICT`/`INSERT OR
/// REPLACE` upsert targets must have no *unnamed* second unique key
/// -- unlike PostgreSQL's `ON CONFLICT (cols)`, which names the exact
/// constraint a conflict is checked against, MariaDB's `ON DUPLICATE
/// KEY UPDATE` fires on *any* unique/primary-key violation the
/// `INSERT` causes, so a second unique key the application does not
/// expect could make the wrong constraint drive the update silently.
///
/// Measured against the real, migrated schema, not assumed from the
/// migration files: three of the four upsert tables
/// (`sprint_records`, `notification_preferences`, `user_view_states`)
/// carry exactly the one key their own `INSERT ... VALUES (...)
/// ON DUPLICATE KEY UPDATE`/`ON CONFLICT` call site already targets.
/// **`sprint_issues` carries a second one** -- `rowid`, the
/// `AUTO_INCREMENT UNIQUE` surrogate `0023_rowid_surrogate_for_
/// ordering.sql` adds (one of the nine tables that migration touches).
/// Named here rather than silently allowed: it cannot actually make
/// `sprints::insert_issue`'s own upsert ambiguous, because the
/// application-level `INSERT` never supplies a `rowid` value of its
/// own (it is `AUTO_INCREMENT`, assigned fresh by the server on every
/// row), so the only unique-key violation that `INSERT` can ever
/// trigger is the primary key (`issue_id`) collision the upsert is
/// actually written for -- a second key that exists but can never be
/// the one that fires, not a second key the upsert could collide on
/// by accident.
#[tokio::test]
async fn no_upsert_table_carries_an_unexpected_second_unique_key() {
    let (pool, _db) = migrated_pool().await;
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT TABLE_NAME, INDEX_NAME FROM information_schema.STATISTICS \
         WHERE TABLE_SCHEMA = DATABASE() AND NON_UNIQUE = 0 \
           AND TABLE_NAME IN ('sprint_records', 'sprint_issues', \
                               'notification_preferences', 'user_view_states') \
         GROUP BY TABLE_NAME, INDEX_NAME \
         ORDER BY TABLE_NAME, INDEX_NAME",
    )
    .fetch_all(&pool)
    .await
    .expect("read information_schema.STATISTICS");

    let mut by_table: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for (table, index) in rows {
        by_table.entry(table).or_default().push(index);
    }

    assert_eq!(
        by_table.get("sprint_records").map(Vec::as_slice),
        Some(&["PRIMARY".to_string()][..]),
        "sprint_records must carry exactly its own PRIMARY KEY"
    );
    assert_eq!(
        by_table.get("notification_preferences").map(Vec::as_slice),
        Some(&["PRIMARY".to_string()][..]),
        "notification_preferences must carry exactly its own PRIMARY KEY"
    );
    assert_eq!(
        by_table.get("user_view_states").map(Vec::as_slice),
        Some(&["PRIMARY".to_string()][..]),
        "user_view_states must carry exactly its own PRIMARY KEY"
    );
    assert_eq!(
        by_table.get("sprint_issues").map(Vec::as_slice),
        Some(&["PRIMARY".to_string(), "rowid".to_string()][..]),
        "sprint_issues must carry exactly its PRIMARY KEY plus the known, harmless \
         AUTO_INCREMENT `rowid` surrogate -- any other second key is the unnamed \
         ambiguity this guard exists to catch"
    );
}

/// `sprints::lock_issue_set_for_sprint`'s own MariaDB body uses a
/// plain `FOR UPDATE` rather than PostgreSQL's `FOR UPDATE OF i`
/// (`OF <table>` is a flat `ERROR 1064` on this backend, confirmed
/// directly) -- this only asserts the query runs without error inside
/// a transaction; the lock's own blocking behaviour is not re-measured
/// here, since it uses the same `FOR UPDATE` primitive every other
/// locked read in this module already exercises.
#[tokio::test]
async fn lock_issue_set_for_sprint_runs_without_error() {
    let (pool, _db) = migrated_pool().await;
    let user_id = uuid::Uuid::new_v4().to_string();
    crate::users::insert(
        &pool,
        &user_id,
        &format!("{user_id}@example.test"),
        "x",
        "Locker",
    )
    .await
    .expect("insert user");
    let team_id = crate::teams::insert(
        &pool,
        "lock test team",
        &format!("lock-test-{user_id}"),
        None,
        &user_id,
    )
    .await
    .expect("insert team");
    let sprint_id = crate::sprints::insert(
        &pool,
        &team_id,
        "lock test sprint",
        None,
        chrono::Utc::now().date_naive(),
        chrono::Utc::now().date_naive(),
    )
    .await
    .expect("insert sprint");

    let mut tx = pool.begin().await.expect("begin");
    crate::sprints::lock_issue_set_for_sprint(&mut tx, &sprint_id)
        .await
        .expect("lock an empty issue set without error");
    tx.commit().await.expect("commit");
}

/// `ISO-001` (`RFC 031` `§9`'s own bound: "closing this is `ISO-001`'s
/// actual job"): the one place in this crate's 14 production
/// `begin_guarded` call sites where `1020` was confirmed to reach a
/// caller through the product's own statement shapes, not a synthetic
/// script -- found by first showing `sprints::start_guarded`'s shape
/// (a plain read, then a lock, then a re-read, then a write) does
/// *not* reproduce it in eleven real trials, then reading
/// `delete_guarded`'s own doc comment (before `ISO-002` deleted it
/// along with the retry it justified), which already named the actual
/// pairing: `update_guarded`/`close_at_guarded` hold
/// `lock_user_capacity_scope` and read-then-blindly-write inside that
/// transaction, while `delete_guarded` is a single autocommit
/// statement with **no** `begin_guarded` transaction to contend for
/// that same lock with -- so it can delete the row out from under an
/// already-open `update_guarded` transaction whose own read already
/// pinned a now-stale snapshot.
///
/// This replays one attempt of `update_guarded`'s own sequence by
/// hand, racing a real call to the public `delete_guarded` -- the
/// hand-rolled replay is only to inject a controlled delay between
/// the read and the write that the real function exposes no hook for
/// (since `ISO-002`, `update_guarded` has no retry loop to bypass
/// either; this was already true before it). Before `ISO-001`'s fix
/// (`begin_guarded`'s MariaDB body setting no isolation level, left on
/// the server's own `REPEATABLE READ` default): A's `UPDATE`, issued
/// after B's `DELETE` has already committed, raised a raw `1020`
/// (`ER_CHECKREAD`) -- measured directly, five-for-five trials, before
/// this function's own fix landed. After it (`READ COMMITTED`
/// explicit): A's same `UPDATE` sees B's commit at statement execution
/// time instead of through a pinned snapshot, so it affects zero rows
/// cleanly rather than raising `1020` -- also five-for-five. This test
/// encodes the post-fix invariant; a return of the pre-fix behaviour
/// fails loudly rather than silently passing.
#[tokio::test]
async fn update_guarded_sees_a_concurrent_unguarded_delete_instead_of_raising_1020() {
    let (pool, _db) = migrated_pool().await;
    let user_id_str = uuid::Uuid::new_v4().to_string();
    crate::users::insert(
        &pool,
        &user_id_str,
        &format!("{user_id_str}@example.test"),
        "x",
        "Iso001",
    )
    .await
    .expect("insert user");
    let token = peisear_auth::jwt::issue(&user_id_str, "iso001@example.test", 0, "iso001-secret")
        .expect("issue token");
    let (user_id, _) = peisear_auth::jwt::verify(&token, "iso001-secret").expect("verify token");

    let cap_id = crate::user_capacities::insert(&pool, &user_id, 5, None, None, None)
        .await
        .expect("seed capacity row");

    let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(2));

    // Task A: one hand-rolled attempt of update_guarded's own
    // sequence -- begin_guarded, lock_user_capacity_scope, find
    // (pins the snapshot here), then the same unconditional UPDATE
    // update_in_tx issues -- hand-rolled only to inject the sleep
    // below, which the real function exposes no hook for.
    let a = {
        let pool = pool.clone();
        let user_id = user_id.clone();
        let cap_id = cap_id.clone();
        let barrier = barrier.clone();
        tokio::spawn(async move {
            barrier.wait().await;
            let mut tx = crate::dialect::begin_guarded(&pool).await.expect("begin");
            crate::dialect::lock_user_capacity_scope(&mut tx, user_id.as_str())
                .await
                .expect("lock");
            let row = crate::user_capacities::find(&mut *tx, &user_id, &cap_id)
                .await
                .expect("find")
                .expect("row exists at the time of this read");
            // Give task B's unguarded DELETE (300ms below) time to
            // commit while this transaction's snapshot is already
            // pinned on the row this read just returned.
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            sqlx::query(
                "UPDATE user_capacities SET points = ?, period_start = ?, period_end = ?, note = ? WHERE id = ? AND user_id = ?",
            )
            .bind(99_i64)
            .bind(row.period_start)
            .bind(row.period_end)
            .bind(row.note.as_deref())
            .bind(&cap_id)
            .bind(user_id.as_str())
            .execute(&mut *tx)
            .await
        })
    };

    // Task B: the real, public, unguarded delete_guarded -- no lock
    // to wait on, so it is delayed by hand instead, to land after
    // A's own read above but before A's own write.
    let b = {
        let pool = pool.clone();
        let user_id = user_id.clone();
        let cap_id = cap_id.clone();
        let barrier = barrier.clone();
        tokio::spawn(async move {
            barrier.wait().await;
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            crate::user_capacities::delete_guarded(&pool, &user_id, &cap_id, None).await
        })
    };

    let a_result = a.await.expect("task A panicked");
    let b_result = b.await.expect("task B panicked");

    assert_eq!(
        b_result.expect("B's unguarded delete must succeed"),
        crate::Guarded::Written(()),
        "B holds no lock, so nothing should block its delete"
    );
    match a_result {
        Ok(res) => assert_eq!(
            res.rows_affected(),
            0,
            "the row B already deleted cannot match A's own UPDATE"
        ),
        Err(e) => {
            const ER_CHECKREAD: u16 = 1020;
            let is_1020 = matches!(
                &e,
                sqlx::Error::Database(db)
                    if db
                        .try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>()
                        .is_some_and(|m| m.number() == ER_CHECKREAD)
            );
            assert!(
                !is_1020,
                "ISO-001 regression: a concurrent unguarded delete raised a raw 1020 \
                 through update_guarded's own statement shape instead of being seen \
                 cleanly at statement execution time: {e}"
            );
            panic!("unexpected database error racing B's delete: {e}");
        }
    }
}
