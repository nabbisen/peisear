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
    let outcome = delete(&pool, &id, "someone_else").await;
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

    delete(&pool, &id, "u").await.expect("author's own delete");
    let comments = list_for_issue(&pool, "i").await.expect("list after delete");
    assert!(
        comments.is_empty(),
        "the author's own delete must remove the row, got {comments:?}"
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
