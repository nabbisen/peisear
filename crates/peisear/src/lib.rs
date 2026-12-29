//! peisear — a minimal, sophisticated, solid, and easy project and issue
//! tracker that also shows how the project — and the people in it — are
//! holding up.
//!
//! This is the public crates.io face of the project. The actual
//! implementation is split across six sibling crates; this crate
//! re-exports four of them. The other two are not re-exported, for
//! two different reasons: `peisear-notify` is a direct dependency,
//! used internally by [`web`]'s dispatch and this crate's own
//! startup logging; `peisear-i18n` is not a direct dependency of
//! this crate at all — it arrives transitively, since every crate
//! below but `peisear-auth` depends on it:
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
///
/// **`CTR-001` (`RFC 043 §5.1`): `Serve` now carries every argument
/// that was not a leading `-` and so was left alone.** Nothing about
/// which arguments are accepted changed — `RFC 026 §4.2` is not
/// reopened, a positional still serves — but a caller who passed one
/// can now be told it was ignored rather than silently discarded.
/// **This is a breaking change to a published type**: `peisear` is
/// published to crates.io and `CliAction` is `pub`, so adding a field
/// to `Serve` breaks anyone matching on it by name without `..`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    Serve { ignored: Vec<String> },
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
    let mut ignored = Vec::new();
    for arg in args {
        let arg = arg.as_ref();
        match arg {
            "--version" | "-V" => return CliAction::PrintVersion,
            "--help" | "-h" => return CliAction::PrintHelp,
            _ if arg.starts_with('-') => return CliAction::Reject(arg.to_string()),
            _ => ignored.push(arg.to_string()),
        }
    }
    CliAction::Serve { ignored }
}

#[cfg(test)]
mod cli_action_tests {
    use super::{CliAction, cli_action};

    #[test]
    fn no_arguments_serves() {
        assert_eq!(
            cli_action(Vec::<&str>::new()),
            CliAction::Serve { ignored: vec![] }
        );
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
    /// argument that is not a leading `-`). `CTR-001` (`RFC 043
    /// §5.1`): it is now also reported, carried on `Serve` as a value
    /// rather than printed from inside this function.
    #[test]
    fn a_positional_argument_still_serves_and_is_reported_as_ignored() {
        assert_eq!(
            cli_action(["some-positional-thing"]),
            CliAction::Serve {
                ignored: vec!["some-positional-thing".to_string()]
            }
        );
    }

    /// `CTR-001`: several positionals are all reported, in the order
    /// they were given — not just the last one, and not deduplicated.
    #[test]
    fn several_positional_arguments_are_all_reported_in_order() {
        assert_eq!(
            cli_action(["first", "second", "third"]),
            CliAction::Serve {
                ignored: vec![
                    "first".to_string(),
                    "second".to_string(),
                    "third".to_string(),
                ]
            }
        );
    }

    /// `CTR-001`: the precedence rule (`the_first_recognised_argument_
    /// wins`, below) extends to a positional sitting after the
    /// recognised option — `peisear --version some-positional-thing`
    /// still prints the version, the same as before this unit, because
    /// `cli_action` returns as soon as it sees `--version` and never
    /// reaches the positional after it. Checked against the
    /// pre-`CTR-001` behaviour before this unit changed anything —
    /// unaffected, since the loop already returned early here.
    #[test]
    fn a_positional_after_a_recognised_option_still_yields_that_options_action() {
        assert_eq!(
            cli_action(["--version", "some-positional-thing"]),
            CliAction::PrintVersion
        );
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
    /// and a non-leading-`-` positional still serves. `CTR-001`: the
    /// positional case now also proves the non-Unicode byte sequence
    /// is reported, not just that it does not panic -- `main.rs`'s own
    /// "neither panics" comment stays true, and the ignored set is a
    /// third thing it must stay true of.
    #[test]
    fn a_lossily_converted_non_unicode_leading_dash_argument_is_rejected_by_name() {
        assert_eq!(
            cli_action(["-\u{FFFD}"]),
            CliAction::Reject("-\u{FFFD}".to_string())
        );
    }

    #[test]
    fn a_lossily_converted_non_unicode_positional_argument_still_serves_and_is_reported() {
        assert_eq!(
            cli_action(["\u{FFFD}"]),
            CliAction::Serve {
                ignored: vec!["\u{FFFD}".to_string()]
            }
        );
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
