use super::*;

#[tokio::test]
async fn insert_then_list_returns_the_row() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;

    let id = insert(&pool, "i", "u", "hello").await.expect("insert");
    let comments = list_for_issue(&pool, "i").await.expect("list");

    assert_eq!(
        comments.len(),
        1,
        "expected exactly one comment, got {comments:?}"
    );
    assert_eq!(comments[0].id, id);
    assert_eq!(comments[0].issue_id, "i");
    assert_eq!(comments[0].author_id, "u");
    assert_eq!(comments[0].body, "hello");
    // `COM-002` round 2: the join must carry the author's own display
    // name, not an unrelated or empty value -- `seed_user` always
    // inserts `"U"`.
    assert_eq!(comments[0].author_display_name, "U");

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn two_comments_are_returned_oldest_first() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;

    let first = insert(&pool, "i", "u", "first")
        .await
        .expect("insert first");
    let second = insert(&pool, "i", "u", "second")
        .await
        .expect("insert second");

    let comments = list_for_issue(&pool, "i").await.expect("list");
    assert_eq!(comments.len(), 2, "expected two comments, got {comments:?}");
    assert_eq!(
        comments[0].id, first,
        "oldest comment must be returned first, got {comments:?}"
    );
    assert_eq!(comments[1].id, second);

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn author_scoped_delete_removes_its_own_row_and_conceals_a_non_authors_attempt() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_user(&pool, "someone_else").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    // A non-author's attempt affects zero rows and must read as
    // `NotFound`, not a refusal that confirms the comment exists --
    // `RFC 034` §5.3's own `delete_guarded`-modeled concealment.
    let outcome = delete(&pool, &id, "i", "someone_else").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "a non-author's delete must read as NotFound, got {outcome:?}"
    );
    let comments = list_for_issue(&pool, "i").await.expect("list");
    assert_eq!(
        comments.len(),
        1,
        "the non-author's attempt must not have deleted the row"
    );

    delete(&pool, &id, "i", "u")
        .await
        .expect("author's own delete");
    let comments = list_for_issue(&pool, "i").await.expect("list after delete");
    assert!(
        comments.is_empty(),
        "the author's own delete must remove the row, got {comments:?}"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn find_own_is_scoped_to_both_the_author_and_the_issue() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_user(&pool, "someone_else").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    seed_issue(&pool, "other_issue", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    let found = find_own(&pool, &id, "i", "u").await.expect("author's own");
    assert_eq!(found.id, id);
    assert_eq!(found.body, "hello");

    let by_non_author = find_own(&pool, &id, "i", "someone_else").await;
    assert!(
        matches!(by_non_author, Err(StorageError::NotFound)),
        "a non-author must get NotFound, got {by_non_author:?}"
    );

    // `COM-003`: a comment id is globally unique, but the URL still
    // names an issue -- a request naming the right comment and the
    // right author, but the *wrong* issue, must not find it either.
    let wrong_issue = find_own(&pool, &id, "other_issue", "u").await;
    assert!(
        matches!(wrong_issue, Err(StorageError::NotFound)),
        "the right author on the wrong issue must get NotFound, got {wrong_issue:?}"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn delete_also_refuses_the_right_author_on_the_wrong_issue() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    seed_issue(&pool, "other_issue", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    let outcome = delete(&pool, &id, "other_issue", "u").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "the right author on the wrong issue must get NotFound, got {outcome:?}"
    );
    let comments = list_for_issue(&pool, "i").await.expect("list");
    assert_eq!(
        comments.len(),
        1,
        "a delete naming the wrong issue must not have deleted the row"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn a_comment_does_not_advance_the_issues_updated_at() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;

    // `RFC 034` §5.3: a comment must not advance `issues.updated_at`,
    // the issue's optimistic-lock token. This is a property of the
    // table this unit does NOT touch, asserted here because nothing
    // written down today otherwise protects it -- the test belongs
    // to this unit even though today's trigger structure already
    // makes a violation impossible by construction (no trigger on
    // `issue_comments` touches `issues` at all).
    let before: DateTime<Utc> = sqlx::query_scalar("SELECT updated_at FROM issues WHERE id = 'i'")
        .fetch_one(&pool)
        .await
        .unwrap();

    insert(&pool, "i", "u", "a comment").await.expect("insert");

    let after: DateTime<Utc> = sqlx::query_scalar("SELECT updated_at FROM issues WHERE id = 'i'")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(
        before, after,
        "a comment must not advance the issue's updated_at"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn a_new_comment_s_question_state_is_none() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;

    insert(&pool, "i", "u", "hello").await.expect("insert");
    let comments = list_for_issue(&pool, "i").await.expect("list");

    assert_eq!(
        comments[0].question_state, None,
        "a comment is not a question until something sets it, got {:?}",
        comments[0].question_state
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn set_question_state_is_read_back_by_list_and_find_own() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    set_question_state(&pool, &id, "i", Some("asked"))
        .await
        .expect("set to asked");
    let comments = list_for_issue(&pool, "i").await.expect("list");
    assert_eq!(comments[0].question_state.as_deref(), Some("asked"));
    let found = find_own(&pool, &id, "i", "u").await.expect("find_own");
    assert_eq!(found.question_state.as_deref(), Some("asked"));

    set_question_state(&pool, &id, "i", Some("answered"))
        .await
        .expect("set to answered");
    let comments = list_for_issue(&pool, "i").await.expect("list after answer");
    assert_eq!(comments[0].question_state.as_deref(), Some("answered"));

    set_question_state(&pool, &id, "i", None)
        .await
        .expect("clear back to not-a-question");
    let comments = list_for_issue(&pool, "i").await.expect("list after clear");
    assert_eq!(comments[0].question_state, None);

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn set_question_state_reports_not_found_for_a_missing_row_or_wrong_issue() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    seed_issue(&pool, "other_issue", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    let missing = set_question_state(&pool, "no-such-id", "i", Some("asked")).await;
    assert!(
        matches!(missing, Err(StorageError::NotFound)),
        "a missing id must read as NotFound, got {missing:?}"
    );

    let wrong_issue = set_question_state(&pool, &id, "other_issue", Some("asked")).await;
    assert!(
        matches!(wrong_issue, Err(StorageError::NotFound)),
        "the right id on the wrong issue must read as NotFound, got {wrong_issue:?}"
    );
    let comments = list_for_issue(&pool, "i").await.expect("list");
    assert_eq!(
        comments[0].question_state, None,
        "a NotFound attempt must not have changed the row"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn the_check_constraint_rejects_a_value_outside_the_three_named_states() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    // `set_question_state` writes whatever it is given; the migration's
    // own CHECK is the real guard, so this is exercised directly
    // rather than through a Rust-level validation this function
    // deliberately does not add (QST-001's own scope: the column's
    // vocabulary is the CHECK constraint's to own).
    let outcome = set_question_state(&pool, &id, "i", Some("open")).await;
    assert!(
        matches!(outcome, Err(StorageError::Database(_))),
        "a value outside ('asked', 'answered', 'withdrawn') must be refused by the CHECK, got {outcome:?}"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn ask_then_answer_moves_asked_to_answered() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    ask(&pool, &id, "i").await.expect("ask");
    let comments = list_for_issue(&pool, "i").await.expect("list");
    assert_eq!(comments[0].question_state.as_deref(), Some("asked"));

    answer(&pool, &id, "i").await.expect("answer");
    let comments = list_for_issue(&pool, "i").await.expect("list after answer");
    assert_eq!(comments[0].question_state.as_deref(), Some("answered"));

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn ask_then_withdraw_moves_asked_to_withdrawn() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    ask(&pool, &id, "i").await.expect("ask");
    withdraw(&pool, &id, "i").await.expect("withdraw");
    let comments = list_for_issue(&pool, "i")
        .await
        .expect("list after withdraw");
    assert_eq!(comments[0].question_state.as_deref(), Some("withdrawn"));

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn ask_refuses_a_comment_that_is_already_a_question() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    ask(&pool, &id, "i").await.expect("first ask");
    let outcome = ask(&pool, &id, "i").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "asking an already-asked comment a second time must be refused, got {outcome:?}"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn answer_and_withdraw_refuse_a_comment_that_was_never_asked() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    let outcome = answer(&pool, &id, "i").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "answering a plain comment must be refused, got {outcome:?}"
    );
    let outcome = withdraw(&pool, &id, "i").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "withdrawing a plain comment must be refused, got {outcome:?}"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn answer_and_withdraw_refuse_a_question_already_answered_or_withdrawn() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    let answered_id = insert(&pool, "i", "u", "one").await.expect("insert");
    ask(&pool, &answered_id, "i").await.expect("ask");
    answer(&pool, &answered_id, "i").await.expect("answer");

    let outcome = answer(&pool, &answered_id, "i").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "answering an already-answered question must be refused, got {outcome:?}"
    );
    let outcome = withdraw(&pool, &answered_id, "i").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "withdrawing an already-answered question must be refused, got {outcome:?}"
    );

    let withdrawn_id = insert(&pool, "i", "u", "two").await.expect("insert");
    ask(&pool, &withdrawn_id, "i").await.expect("ask");
    withdraw(&pool, &withdrawn_id, "i").await.expect("withdraw");

    let outcome = answer(&pool, &withdrawn_id, "i").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "answering an already-withdrawn question must be refused, got {outcome:?}"
    );

    pool.close().await;
    cleanup(&db);
}

#[tokio::test]
async fn transitions_are_scoped_to_the_right_issue() {
    let (pool, db) = migrated_pool().await;
    seed_user(&pool, "u").await;
    seed_project(&pool, "p", "u").await;
    seed_issue(&pool, "i", "p", "u").await;
    seed_issue(&pool, "other_issue", "p", "u").await;
    let id = insert(&pool, "i", "u", "hello").await.expect("insert");

    let outcome = ask(&pool, &id, "other_issue").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "the right id on the wrong issue must be refused, got {outcome:?}"
    );

    ask(&pool, &id, "i").await.expect("ask on the right issue");
    let outcome = answer(&pool, &id, "other_issue").await;
    assert!(
        matches!(outcome, Err(StorageError::NotFound)),
        "answer on the wrong issue must be refused, got {outcome:?}"
    );

    pool.close().await;
    cleanup(&db);
}
