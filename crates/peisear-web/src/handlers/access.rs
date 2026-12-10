//! Shared write-permission check (`RFC 035`).
//!
//! `projects::find_accessible` means *may read* and is unchanged by
//! this module. [`writable_project`] means *may write*, applying the
//! convention already documented on
//! [`peisear_storage::teams::role_for`] — read the actor's role, test
//! `can_write()` — in the one place every write route calls, rather
//! than each route remembering to re-apply it. [`can_write_project`]
//! is the same rule as a plain boolean (`RFC 035` §3, `PERM-002`),
//! for a handler that already holds the `Project` and needs a
//! rendering decision rather than a result to propagate with `?`.

use peisear_core::Project;
use peisear_storage::{Pool, projects, teams};

use crate::{AppError, AppResult};

/// May this actor *write* project content?
///
/// A personal project (`team_id` is `None`) has no role to consult:
/// `find_accessible`'s own `WHERE` has already proved
/// `owner_id = user_id` on that branch, and refusing on `None` would
/// refuse the project's own owner — a worse defect than the one this
/// helper replaces. A team project defers to `can_write()`.
///
/// This is a point-in-time read (`RACE-003`): a role changed in the
/// gap between this check and the write it guards is not seen by the
/// action in flight, the same acceptance `teams::role_for`'s own doc
/// comment states. Not to be closed by a transaction around a
/// handler body.
pub(crate) async fn writable_project(
    db: &Pool,
    project_id: &str,
    user_id: &str,
) -> AppResult<Project> {
    let project = projects::find_accessible(db, project_id, user_id).await?;
    if can_write_project(db, &project, user_id).await? {
        Ok(project)
    } else {
        Err(AppError::Forbidden)
    }
}

/// The same rule [`writable_project`] enforces, as a `bool` rather
/// than an `AppResult<Project>` — for a read-only handler that has
/// already fetched `project` via `find_accessible` and needs to know
/// whether to render a write control, not whether to refuse the
/// request outright.
pub(crate) async fn can_write_project(
    db: &Pool,
    project: &Project,
    user_id: &str,
) -> AppResult<bool> {
    match project.team_id.as_deref() {
        None => Ok(true),
        Some(team_id) => Ok(teams::role_for(db, team_id, user_id)
            .await?
            .is_some_and(|role| role.can_write())),
    }
}
