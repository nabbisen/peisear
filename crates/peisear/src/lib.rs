//! peisear — a minimal, sophisticated, solid, and easy project and issue
//! tracker that also shows how the project — and the people in it — are
//! holding up.
//!
//! This is the public crates.io face of the project. The actual
//! implementation is split across five sibling crates; this crate
//! re-exports four of them (`peisear-notify` is a dependency used
//! internally by [`web`]'s dispatch and this crate's own startup
//! logging, and is not re-exported here):
//!
//! - [`core`] — pure domain types (`User`, `Project`, `Issue`,
//!   `IssueStatus`, `Priority`, `CurrentUser`).
//! - [`auth`] — password hashing (argon2id) and JWT issue/verify,
//!   framework-agnostic.
//! - [`storage`] — sqlx-backed persistence layer with per-table query
//!   modules and a swappable [`storage::Pool`] type alias.
//! - [`web`] — the axum + Leptos SSR HTTP surface, including
//!   [`web::build_router`] and [`web::AppState`].
//!
//! The runnable server binary (`peisear`) is provided by this crate as
//! `cargo install peisear`. End users will normally only need that;
//! the re-exports here exist so consumers integrating peisear's
//! libraries — for instance, a CLI admin tool sharing the domain
//! vocabulary, or a custom front-end on the same storage — can depend
//! on a single crate (`peisear`) instead of pinning every sub-crate
//! individually.
//!
//! ## Example: bootstrapping the same server the binary does
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use peisear::storage::pool;
//! use peisear::web::{AppState, Config, build_router};
//!
//! let config = Config::from_env()?;
//! let db = pool::connect(&config.database_url).await?;
//! pool::migrate(&db).await?;
//!
//! let state = AppState {
//!     db,
//!     jwt_secret: config.jwt_secret,
//!     cookie_secure: config.cookie_secure,
//! };
//! let app = build_router(state);
//!
//! // Already a `SocketAddr` -- `Config::from_env` parses and
//! // validates `BIND_ADDR` by name; nothing here can fail on it.
//! let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
//! axum::serve(listener, app).await?;
//! # Ok(())
//! # }
//! ```
//!
//! See [the README](https://github.com/nabbisen/peisear) for the
//! architecture rationale and the
//! [docs/ tree](https://github.com/nabbisen/peisear/tree/main/docs)
//! for guides on installation, configuration, deployment, and
//! security.

pub use peisear_auth as auth;
pub use peisear_core as core;
pub use peisear_storage as storage;
pub use peisear_web as web;

/// `VER-001` (`RFC 026` `§3`, `§4.2`): what `main` does with its own
/// arguments, pulled out as a pure function per `NFR-MNT-001` so it is
/// unit-testable without a process to spawn or a port to bind.
///
/// `--version`/`-V` and `--help`/`-h` are recognised; a bare
/// invocation (no arguments) serves, unchanged; anything else that is
/// not a leading `-` argument also serves, unchanged — this unit does
/// not start rejecting undocumented positional arguments. **Anything
/// else beginning with `-` is refused by name** rather than silently
/// starting a server, which is `RFC 026` `§4.2`'s own point: today's
/// defect is not that `--version` prints nothing, it is that it looks
/// like success.
///
/// **If several arguments are given, the first recognised one wins.**
/// A decision, not an accident: `peisear --version --bogus` prints the
/// version and exits before `--bogus` is ever considered, the same way
/// `peisear --bogus --version` is refused on `--bogus` without
/// reaching the flag after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Serve,
    PrintVersion,
    PrintHelp,
    Reject(String),
}

/// Takes the arguments **after** the program name — the caller passes
/// `std::env::args().skip(1)`, so this function never has to know
/// about `argv[0]`.
pub fn cli_action<I, S>(args: I) -> CliAction
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    for arg in args {
        let arg = arg.as_ref();
        match arg {
            "--version" | "-V" => return CliAction::PrintVersion,
            "--help" | "-h" => return CliAction::PrintHelp,
            _ if arg.starts_with('-') => return CliAction::Reject(arg.to_string()),
            _ => {}
        }
    }
    CliAction::Serve
}

#[cfg(test)]
mod cli_action_tests {
    use super::{CliAction, cli_action};

    #[test]
    fn no_arguments_serves() {
        assert_eq!(cli_action(Vec::<&str>::new()), CliAction::Serve);
    }

    #[test]
    fn version_long_and_short_print_version() {
        assert_eq!(cli_action(["--version"]), CliAction::PrintVersion);
        assert_eq!(cli_action(["-V"]), CliAction::PrintVersion);
    }

    #[test]
    fn help_long_and_short_print_help() {
        assert_eq!(cli_action(["--help"]), CliAction::PrintHelp);
        assert_eq!(cli_action(["-h"]), CliAction::PrintHelp);
    }

    /// Unchanged behaviour: a positional argument nobody documents
    /// today still serves, same as before this unit. This is not the
    /// round that starts rejecting it (`RFC 026` `§4.2`'s own "a bare
    /// `peisear` with no arguments is unchanged" extends to any
    /// argument that is not a leading `-`).
    #[test]
    fn a_positional_argument_still_serves() {
        assert_eq!(cli_action(["some-positional-thing"]), CliAction::Serve);
    }

    #[test]
    fn an_unrecognised_leading_dash_argument_is_rejected_by_name() {
        assert_eq!(
            cli_action(["--bogus"]),
            CliAction::Reject("--bogus".to_string())
        );
        assert_eq!(cli_action(["-x"]), CliAction::Reject("-x".to_string()));
    }

    /// Found in review (`VER-001` §5): `std::env::args()` panics while
    /// iterating on an argument that is not valid Unicode, which made
    /// this unit's own worst-case presentation -- a Rust panic -- the
    /// one a mistyped argument could reach. `main` now calls
    /// `args_os()` and converts each argument with `to_string_lossy()`
    /// before handing it to `cli_action`, so `cli_action` itself never
    /// sees raw bytes -- these two tests use the same lossy-converted
    /// shape `main` would produce (a replacement character, `U+FFFD`,
    /// standing in for the byte that is not valid UTF-8) to prove the
    /// two documented outcomes still hold once the input is lossy
    /// rather than panicking: a leading `-` is still refused by name,
    /// and a non-leading-`-` positional still serves.
    #[test]
    fn a_lossily_converted_non_unicode_leading_dash_argument_is_rejected_by_name() {
        assert_eq!(
            cli_action(["-\u{FFFD}"]),
            CliAction::Reject("-\u{FFFD}".to_string())
        );
    }

    #[test]
    fn a_lossily_converted_non_unicode_positional_argument_still_serves() {
        assert_eq!(cli_action(["\u{FFFD}"]), CliAction::Serve);
    }

    /// The precedence rule, both directions: the *first* recognised
    /// argument wins, whether that is a flag followed by another flag
    /// or a flag followed by garbage that is never reached.
    #[test]
    fn the_first_recognised_argument_wins() {
        assert_eq!(
            cli_action(["--version", "--bogus"]),
            CliAction::PrintVersion
        );
        assert_eq!(
            cli_action(["--bogus", "--version"]),
            CliAction::Reject("--bogus".to_string())
        );
    }
}
