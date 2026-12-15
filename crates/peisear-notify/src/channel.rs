//! Channel dispatch. Per-channel I/O, called by
//! `dispatch::process_event` once filters and cooldown have
//! cleared.
//!
//! ## Channels
//!
//! - **`in_app`**: no-op. The audit row inserted by
//!   `dispatch::process_event` *is* the in-app artefact; the
//!   inbox query reads from `notifications`.
//! - **`email`**: SMTP via [`crate::email::send_email`]. Returns
//!   [`ChannelSendError::Skipped`] when the SMTP config is
//!   absent (graceful — see Q4 in 0.16.0 design notes), or
//!   [`ChannelSendError::Send`] with the upstream error
//!   wrapped if the SMTP exchange itself fails.
//! - **`webhook`**: still a log stub. Real implementation is a
//!   separate piece of work (Phase 2) -- see [`is_network`]'s own
//!   doc comment for what that implementation must also do.
//!
//! [`is_network`] names which channels `dispatch::process_event`
//! must send *after* the notification row exists (`RFC 039 §3`):
//! today, exactly `email`.

use std::time::Duration;

use peisear_core::notifications::channel as channel_id;

use crate::config::SmtpConfig;
use crate::dispatch::DispatchEvent;
use crate::email::EmailError;

/// Whether sending via `channel` can block on a network round trip
/// whose outcome isn't known locally -- the property `dispatch.rs`'s
/// insert-before-send split (`RFC 039 §3`) actually needs, named as a
/// property of the channel rather than left as a one-off inequality
/// against `EMAIL` (`ROW-001` round 2). `email` is the only one today;
/// `in_app` is a no-op and `webhook` is still a log stub. **When
/// `webhook` becomes a real POST, flipping it to `true` here is the
/// whole change** -- `dispatch.rs`'s loop reads this function, not a
/// hard-coded list, so a second network channel cannot land on the
/// wrong side of the insert by someone forgetting a second place to
/// edit.
pub fn is_network(channel: &str) -> bool {
    channel == channel_id::EMAIL
}

/// How long one email send (connect, login, send, quit — the whole
/// of [`crate::email::send_email`]) may run before `RFC 039` calls it
/// dead rather than merely slow. Before this bound existed, a mail
/// host that accepted the TCP connection and then went quiet never
/// returned on its own — measured at 90 seconds with no error and no
/// upper bound, because neither `peisear-notify` nor `wasm-smtp-tokio`
/// contained a single `timeout` or `Duration` anywhere in the send
/// path. A `const`, not an env var: nothing has suggested anyone
/// needs to tune it, and a knob is a support cost forever.
const EMAIL_SEND_TIMEOUT: Duration = Duration::from_secs(10);

/// One-channel send outcome. The dispatch loop distinguishes
/// `Skipped` (channel was unavailable but that's fine) from
/// `Send` (channel was supposed to work and didn't) so it can
/// log at the right level.
#[derive(Debug, thiserror::Error)]
pub enum ChannelSendError {
    /// Channel is intentionally not available right now (e.g.
    /// SMTP not configured, no destination address known).
    /// The dispatch loop logs this at debug level.
    #[error("channel skipped: {0}")]
    Skipped(&'static str),

    /// Channel attempted to deliver and failed. The dispatch
    /// loop logs this at warn level.
    #[error("send error: {0}")]
    Send(String),

    /// Email-specific failure (network, auth, protocol).
    #[error(transparent)]
    Email(#[from] EmailError),

    /// Channel name not recognised. Indicates a bug.
    #[error("unknown channel: {0}")]
    UnknownChannel(String),
}

/// Dispatch one event via one channel. The function knows
/// nothing about preferences, cooldown, or audit rows; those
/// are the dispatch loop's job.
pub async fn send_via_channel(
    channel: &str,
    event: &DispatchEvent,
    smtp: Option<&SmtpConfig>,
    user_email: Option<&str>,
) -> Result<(), ChannelSendError> {
    match channel {
        channel_id::IN_APP => {
            // The audit row carries this. Nothing to send.
            Ok(())
        }
        channel_id::EMAIL => {
            // Graceful degradation per Q4: if SMTP isn't
            // configured, skip rather than fail. The send-time
            // log line tells an operator what's happening.
            let Some(cfg) = smtp else {
                tracing::debug!(
                    user_id = %event.user_id,
                    kind = %event.kind,
                    "email channel: SMTP not configured, skipping",
                );
                return Err(ChannelSendError::Skipped("SMTP not configured"));
            };
            let Some(to) = user_email else {
                tracing::debug!(
                    user_id = %event.user_id,
                    kind = %event.kind,
                    "email channel: no recipient address, skipping",
                );
                return Err(ChannelSendError::Skipped("recipient email unknown"));
            };

            match tokio::time::timeout(
                EMAIL_SEND_TIMEOUT,
                crate::email::send_email(cfg, to, &event.title, &event.body),
            )
            .await
            {
                Ok(Ok(())) => {
                    tracing::info!(
                        user_id = %event.user_id,
                        kind = %event.kind,
                        "email channel: delivered",
                    );
                    Ok(())
                }
                Ok(Err(err)) => Err(ChannelSendError::from(err)),
                Err(_elapsed) => {
                    tracing::warn!(
                        user_id = %event.user_id,
                        kind = %event.kind,
                        timeout = ?EMAIL_SEND_TIMEOUT,
                        "email channel: send timed out, no reply from the mail host",
                    );
                    Err(ChannelSendError::Send(format!(
                        "timed out after {EMAIL_SEND_TIMEOUT:?} with no reply"
                    )))
                }
            }
        }
        channel_id::WEBHOOK => {
            // Stub. Real impl reads a per-user webhook URL
            // from preferences (column to be added) and POSTs.
            // Today we log and succeed; webhook configuration
            // UI will land alongside this in a follow-up. When
            // the POST is real, it belongs on the network side
            // of `is_network` above -- that flip is the whole
            // change dispatch.rs's insert-before-send ordering
            // needs to keep covering webhook too.
            tracing::info!(
                user_id = %event.user_id,
                kind = %event.kind,
                title = %event.title,
                "[webhook-stub] would POST notification",
            );
            Ok(())
        }
        other => Err(ChannelSendError::UnknownChannel(other.to_string())),
    }
}

#[cfg(test)]
mod tests;
