//! Shared write-permission check (`RFC 035`).
//!
//! `projects::find_accessible` means *may read* and is unchanged by
//! this module. [`writable_project`] means *may write*, applying the
//! convention already documented on
//! [`peisear_storage::teams::role_for`] — read the actor's role, test
//! `can_write()` — in the one place every write route calls, rather
//! than each route remembering to re-apply it.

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
    match project.team_id.as_deref() {
        None => Ok(project),
        Some(team_id) => match teams::role_for(db, team_id, user_id).await? {
            Some(role) if role.can_write() => Ok(project),
            _ => Err(AppError::Forbidden),
        },
    }
}
