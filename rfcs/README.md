# peisear RFCs

Design records for this project. Governed by
[RFC 000 — RFC lifecycle policy](./done/000-rfc-lifecycle-policy.md),
which lives in `done/` per its own self-application clause.

**The folder is the source of truth for an RFC's state.** The `Status`
field inside each file mirrors it; if the two disagree, the folder wins.

## Layout

```
rfcs/
  README.md      ← this index
  proposed/      ← open for review; implementer should not start
  accepted/      ← review complete; implementer may start
  done/          ← shipped
  archive/       ← withdrawn or superseded
  handoffs/      ← implementation companions, keyed by RFC number
```

This project uses the policy's **5-folder variant**. The policy
recommends the 4-folder shape by default and reserves the fifth for
projects where "the maintainer signed off" is a distinct event from
"the implementer finished" — which holds here: the architect designs,
the owner approves, the dev team implements.

## Accepted

Design settled. Implementation may begin.

| ID | Title | Target |
|----|-------|--------|
| 049 | [The other direction](./accepted/049-the-other-direction.md) — **accepted 2026-12-29** by the owner, *“Accepted.”*, proposed the same day. Every documentation mechanism here runs **document → tree**: it takes a claim that is written and checks it, so **omission is invisible by construction**. The 2026-12-29 audit measured **45 corrections across 22 files**, the oldest standing **73 of 80 releases**. This decides the direction and the principle that makes it mechanisable — **a rule's population is obtained mechanically and asserted by its own test, never inferred from prose** — honouring `REQ-003`'s bound rather than relaxing it. Two rules follow: **11**, rule 10 read backwards over the register's own backend list, and **12**, `docs/README.md`'s link set against `docs/` both ways, which is rule 3's shape aimed at a second pair. **Corrections land before either rule** (`DOCS-005`). **Accepted twice**: the first acceptance came with *“verify carefully it matches my fundamental philosophy”* and the check found four false present-tense claims and three deferred decisions, so the text went back — `TT-007` had been cited as an ordering record it is not, through four published files. Resolving question 1 by measurement **overturned its own default** and found that series `090` as scoped could not make rule 11 green, adding `AUD-011`. | `0.87.0` |
| 048 | [A test owns its database](./accepted/048-a-test-owns-its-database.md) — **accepted 2026-12-27** by the owner, *“Yes.”*, proposed 2026-12-26. **Supersedes [`RFC 045`](./archive/045-a-database-nobody-resets.md)** rather than amending it, and says why that choice was the architect's and rejectable. `ISO-001` measured both designs: a database per test closes **all three** races this work found, costs **+3s and +12s** per step on CI's own runner, and is **24 lines smaller** because it deletes the guard `RFC 045` itself added. **One rule — a test owns its database** — with writing only rows it alone names kept as a named, enumerated exception rather than an equal second option. **The cleanup fix lands first** and may stop the release, which `§8` calls a success rather than a failure; `SED-001` step 2 is **cancelled**; both backends **unpin**. **Accepted three times**: the first two acceptances came with *“verify carefully it matches my fundamental philosophy”* and each verification found three false statements in it, all six being present-tense claims about this repository that carried no citation — the rule itself was narrowed, a census corrected, and a release-stopping bound restated after its figure proved wrong by twentyfold. The third acceptance moved the rule's reader into `§5.2`, so the rule arrives in the same commit as the check that reads it. | `0.86.0` |
| 044 | [A convention nobody reads](./accepted/044-a-convention-nobody-reads.md) — **accepted 2026-12-24** by the owner, *"Accepted. Proceed on the next."*, proposed the same day and unamended, `0.85.0`'s **first and only leg**, whose row he authorized the same day. **Sibling of `RFC 041` for conventions rather than claims.** `RFC 041` ruled that a *claim* about this repository is read by a check or removed; this one answers the document that already drew the lesson and drew it one notch short — *"an unwritten convention is one that drifts"*, written beside the retitling of seven releases at `0.48.0`. **It was written, and it drifted anyway**: seven of forty-five release titles departed from the owner's decision of 2026-10-10, **four tag messages lost the notes link that document says a tag exists to carry**, and this index was missing **eight of forty-seven** RFCs with its next-free-number line stale by thirteen. The owner found the first himself, on the published page. **The tag half is permanent** — a tag message cannot be edited, and `§7` does not propose a force-push. **`§3` is the verification record**: the architect's own placement claims were struck before acceptance — no workflow triggers on a tag push at all, a check cannot *prevent* a wrong tag message but only *detect* one, and the remedy as first written rested on a new unwritten convention, *wait for the check*, which is the defect one level up. The one placement that could not be ignored is the one that **withholds the five binaries**, ruled out because it trades a user's problem for a maintainer's. **`§4` closes a question the project priced and left open**: `changelog_scan.rs` records that a heading mandate is a format rule and *format rules are the owner's*, *"one decision and ten lines away"* — he made the decision, his word was **may**, so the ten lines are **not** written. Proposes no requirement and changes nothing a user runs. | `0.85.0` |
| 043 | [The contract the product states](./accepted/043-the-contract-the-product-states.md) — **accepted 2026-12-21** by the owner, *"Yes. Accepted."*, proposed the same day and **unamended** — the fourth in a row accepted as written. **A statement the product makes to a user about what it accepts or supports is kept, or it is not made** — `RFC 041`'s rule turned outward, from claims about this repository to the product's own words. **Two statements were wrong and one was fine, with the population closed at three**: the CLI's refusal enumerated the options it accepts while a positional argument was accepted, discarded and never mentioned, so `peisear /etc/peisear.toml` started a server that had read none of it; `.github/SECURITY.md`'s supported-versions table read `0.2.x` against a published `0.82.x` and contradicted its own prose two lines above; `HELP_TEXT` was read and **claims no enumeration**, so it was out of scope. **Written from the wreckage of a scope the owner had already accepted** — he asked that each of three units be verified against his fundamental philosophy and **the verification struck all three** (`§3`). Implemented by series [`087`](./handoffs/087-the-contract-the-product-states/README.md). | `0.83.0` |
| 042 | [The list that outgrows its page](./accepted/042-the-list-that-outgrows-its-page.md) — **accepted 2026-12-20** by the owner, *"Accepted."*, proposed the same day and **unamended** — the third in a row accepted as written, and the second where the verification he ordered had already reversed its author's own answers before publication. **Five, this time** (`§3`), every one the architect's. A list that grows without bound is a page that eventually fails the reader holding it, and the question is answered once rather than per surface. Implemented by series [`086`](./handoffs/086-the-list-that-outgrows-its-page/README.md). | `0.82.0` |
| 041 | [A claim nobody reads](./accepted/041-a-claim-nobody-reads.md) — **accepted 2026-12-19** by the owner, *"Accepted."*, proposed the same day and **unamended**. **A claim about this repository is read by a check, or it is removed — and removal is the first answer, not the fallback.** From the owner's own subject, raised 2026-12-16 *before* the instances in `§1.1` were found. **The verification he ordered reversed three of the architect's answers** before the document was written, so the RFC stands on the corrected basis rather than the proposed one. Of the four stale claims it found, two were **removed** rather than given a reader, one was corrected, one was left as the owner's policy decision, and **no check was added**. The parent of `RFC 044`, which applies the same rule to **conventions**. Implemented by series [`085`](./handoffs/085-a-claim-nobody-reads/README.md). | `0.81.0` |
| 040 | [One crypto backend](./accepted/040-one-crypto-backend.md) — **accepted 2026-12-15** by the owner, who pointed the dev team at the architect's decision request and asked that it be followed. **From `ISSUE-009`, a defect the dev team found incidentally while building `ROW-001`'s required test and reported rather than fixed** — because choosing a crypto backend was judged not theirs to make unilaterally, which is the judgement this project wants. **The architect's own re-verification found the defect worse than first reported, not narrower.** Implemented by series [`084`](./handoffs/084-one-crypto-backend/README.md). | `0.81.0` |
| 039 | [The row before the send](./accepted/039-the-row-before-the-send.md) — **accepted 2026-12-15** by the owner, who pointed the dev team at the architect's decision request and asked that it be followed, after that request had already been checked against his philosophy once and revised. **A send that never returns**, surfaced while measuring `STO-001` in series `082`. **Its own re-read withdrew the architect's first recommended fix** — a single timeout — once one more measurement showed a timeout alone bounds the stall without ending the coupling it was meant to fix. Implemented by series [`083`](./handoffs/083-the-row-before-the-send/README.md). | `0.81.0` |
| 038 | [Which storage, and how many instances](./accepted/038-which-storage-and-how-many-instances.md) — **accepted 2026-12-14** by the owner, *"Accepted."*, proposed the same day and unamended, entry criterion 1 for `0.81.0`, whose **first leg** the owner authorized the same day. From his own observation that `README.md` assumes SQLite while some readers need an RDBMS for a full service. **Two decisions**: a reader is told at the front door that a storage choice exists, with the caveat that every published artefact is SQLite-only; and **the multi-instance question gets exactly one owning page whose answer is measured before it is written**. Today `scaling.md` calls wanting multiple instances *"the PostgreSQL line"* and `background-jobs.md` points back at `scaling.md`, so **neither answers it** — while `jobs::spawn_all` spawns two in-process loops per instance, the snapshot loop detects **edges** and submits notification candidates, and `notifications` has **no `UNIQUE` constraint**. So whether two instances send one notification or two turns on an unmeasured race. **A duplicate snapshot row is disk; a duplicate email is somebody's inbox.** Proposes no requirement and no code change; `§5` forbids writing the sentence before the measurement. | `0.81.0` |
| 037 | [A secret that cannot be printed](./accepted/037-a-secret-that-cannot-be-printed.md) — **accepted 2026-12-13** by the owner, *"Both accepted with your recommendations."*, proposed the same day and unamended, with its leg authorized into `0.80.0` in the same breath; publication had been authorized earlier the same day on the sequencing in its `§7` (public as a proposal, **the fix in the same release**). **One rule**: a type that carries a secret implements `Debug` by hand and redacts it — the decision this project already made once for `Config`'s signing key at `0.50.0`, *"two hazards closed while neither was yet leaking"*, applied to the types it was never applied to. **Five of six credential-carrying structs derive `Debug` today**, including `SmtpConfig`, which is `pub` in a published crate, so a downstream consumer's `debug!("{config:?}")` leaks their own SMTP password. **`§1` measures that no path prints any of them today** — a hazard, not a leak — and `§6` is the deliverable: two scan rules, the second by type, because a field-name scan would never have seen `DispatchContext` holding the SMTP config one level deeper. **Does not retire the capture test** (`FIX-004`'s subject) — it makes it a backstop instead of the only defence. | 0.80.0 |
| 036 | [A red run that names its cause](./accepted/036-a-red-run-that-names-its-cause.md) — **accepted 2026-12-12** by the owner, *"Accepted."*, proposed the same day and unamended, release-cycle entry criterion 1 for `0.80.0`, whose **first leg** the owner authorized the same day. **Two decisions.** A test fixture states its own resource limits and its own failure message, instead of borrowing production's pool (`max_connections(8)`, a **5-second** `acquire_timeout`) and panicking with text that cannot tell a full `/tmp` from a slow runner — a case `tests/common/server.rs`'s own comment already names and cannot distinguish. And a flake is **reproduced before it is repaired**, with nothing deleted, `#[ignore]`d, retried or quarantined to make a suite green. **It names no cause for either flake**, because neither has been measured to one, and it picks no pool number. **Its `§1`(b) corrects the `0.80.0` row that proposed it, hours after that row was written**: the job that flaked runs `--test-threads=1`, so the pool timeout fired on a single-threaded run and the pin does not prevent it — the three subjects share a release and a property, not a cause. `NFR-REL-004` moves only on evidence, and `§6` refuses a consecutive-green-runs rule on this project's own history of retiring one and then carrying the retired sentence as a present-tense claim (`requirements.md §10.43`). **Proposes no requirement and changes no shipped behaviour.** | `0.80.0` |
| 035 | [Where a write permission lives](./accepted/035-where-a-write-permission-lives.md) — **accepted 2026-12-10** by the owner, *"Yes. Accepted."*, proposed the same day and unamended, `0.79.0`'s **first leg**, whose sequence the owner authorized the same day: this before `RFC 034`'s conversation, because `FR-COM-001` delegates to the issue's own access check. One decision — every write route applies the capability convention already documented on `teams::role_for` (`can_write()`) through **one helper**, instead of each route remembering to apply it, and a control a refused actor cannot use is not rendered. **Its `§4` records a reversal**: the architect recommended a write-scoped SQL sibling before the census and withdrew it after, because that would give one rule two homes. | `0.79.0` |
| 034 | [What changed, who, and never why](./accepted/034-what-changed-who-and-never-why.md) — **accepted 2026-12-10** by the owner, *"Yes. Accepted."*, proposed the same day and **amended twice before acceptance on two philosophy reviews** — the second of which withdrew the notification trigger and the `kind` column outright. **Release-cycle entry criterion 1 for `0.79.0` is met by this file being here**; the row was authorized the same day, which is a different decision, and neither is the cut. **This product records what changed and who, and has nowhere to put why.** Answers the five axes the owner named on 2026-12-05 — roles, workflows, kinds, purposes, lifecycle — one section each, and treats the enumeration of kinds as one of the questions: **a kind must give the thing a closing condition, a trigger, or a retrieval path, or it is a label**, by which test *report* is refused, *question* earns a later increment as the only kind with a closing condition, and *decision* waits on search coverage. **Four of its decisions are decisions not to build something.** `issue_events` is **not** widened: all **20** of its production reads filter `event_type = 'status_changed'` and four of its five written kinds have no reader, so the rebuild SQLite would need — this project's first, on its default backend, against an append-only log — would buy a row nothing selects whose only function is to outlive a comment its author deleted, in a product whose own requirements call admin *"a management role, not an oversight role"*. A comment is **not editable**, and is deleted by its author behind the interstitial `§17.4` already requires. **No kinds ship, and no column to hold one** — the `kind` column this document first proposed is withdrawn, because its justification (a future retrofit cost) contradicted the RFC's own measurement: only *constraint* alteration is hard on SQLite, and six migrations here already `ALTER TABLE ADD COLUMN`. **And it sends no notification at all**: the trigger it first proposed as phase 3 is **withdrawn 2026-12-10 on the owner's second philosophy review**, because every kind this product sends today is a second telling of something `/today`'s *Read first* panel already states from the same two constants, so the 24-hour cooldown costs a repetition — while a conversation's fact is visible nowhere else, making the same cooldown drop *the only signal, silently and with no record*, and the inbox's rule *"you will be told, except when you will not"*. The kind whose condition persists, and which the cooldown therefore throttles honestly, is *question* — so the trigger belongs with that kind, not with the plain conversation. **Both are structure added before the design needed it, for two different reasons** — the column was bought with a future-cost argument, which is the instrument the owner's first verification instruction removed from the `0.79.0` row; the trigger was built ahead of any evidence of the harm it addressed, and what it cost was the reliability of a surface that is reliable today. **Corrects two claims the `0.79.0` row carried**: there is no history pane (`issue_events` is read by **0** files under `peisear-web/src/`, and `FR-HLT-007`'s history limb is deferred), and the two notification kinds are `burnout_overload`/`burnout_stalled`, not the metric names the row gave. Proposes `FR-COM-001` and `FR-COM-002`; `FR-COM-003` was proposed and withdrawn, so the number stays free | 0.79.0 |
| 033 | [The API nothing calls](./accepted/033-the-api-nothing-calls.md) — **accepted 2026-12-09** by the owner, *"Accepted."*, proposed the same day and **unamended**. Authorizes `§2`'s decision and the three obligations attached to it. **Its scope was authorized separately and earlier the same day**: asked what a bare *"Authorized."* authorized, the owner chose *"rider first, then cut"* — which settled **whether** and **in which order**, while the acceptance settled **what**. **Neither is the cut**, which is exit criterion 7 and was a third decision still outstanding at the time. Release-cycle entry criterion 1 for its leg. | `0.78.0` |
| 032 | [The page that protects an operator's data](./accepted/032-the-page-that-protects-an-operators-data.md) — **accepted 2026-12-08** by the owner, *"Accepted."*, proposed the same day and **unamended**. Authorizes both of `§2`'s decisions and the two requirements in `§3` — which became `NFR-SEC-008` and `NFR-REL-013`, the latter still **`Partial`** today on its one unproved `rsync` line. **Short by intent**, on criterion 1's own words that *"an RFC may be as short as its decision"* — and it exists because the first version of the `0.78.0` row wrongly claimed the leg needed no RFC at all. | `0.78.0` |
| 031 | [Contention, answered once instead of three ways](./accepted/031-contention-answered-once.md) — **accepted 2026-12-08** by the owner, *"Accepted."*, proposed the same day and **unamended**. Authorizes `§3`'s decision (`READ COMMITTED`, **set explicitly**), `§5`'s **deletion** of the retry compensation, and `§6`'s default of `503` with `Retry-After`; and confirms `§4`'s measurement as **closing** the read-stability question rather than defaulting it. Release-cycle entry criterion 1 for `0.78.0`, whose row was authorized the same day — **the row, not the cut**. | `0.78.0` |
| 030 | [The population no one has to remember](./accepted/030-the-population-no-one-has-to-remember.md) — **accepted 2026-12-05**, without amendment, proposed the same day. Companion to `RFC 028` `§7`'s deferred conformance leg and the mechanism for `RFC 021` `§3` condition 3. **Derives the per-backend test population from `cargo metadata`** and runs every target in it, one explicitly-named `--test` at a time, refusing an empty derivation rather than reporting green on it, and accumulating failures instead of stopping at the first — so condition 3's *“not a subset chosen by hand”* becomes literally true and no hand-written list exists on either backend. **`§3` was reversed before acceptance** on the owner's review: the first version proposed *checking* a hand-written list, which would have kept 35 lines, added 35 more for MariaDB and a YAML parser besides, to guard a decay with **zero** instances while declining to fix the prose drift that has **two** — the comment reading *“34”* and *“33”* four lines apart against the 35 the job runs. **Its acceptance confirms `§4`**: `peisear-notify` stays an open condition 3 gap, and no check is added in `crates/` | 0.77.0 |
| 029 | [Only a check keeps a document honest](./accepted/029-only-a-check-keeps-a-document-honest.md) — **accepted 2026-12-05** by the owner, without amendment, proposed the same day. Four documents asserted things about themselves that no check read, and each had gone wrong in a way a string comparison would have caught. States the rule that a document which claims something checkable should be checked, and applies it to four: `requirements.md` and `external-design.md`'s `Covers release` field, the changelog's archive links and its dated section, the tag-notes rule, and a series `README`'s governing-RFC path. **Its acceptance also records what it declines**: `§3.2`'s Appendix C row check was offered and not adopted, so a future reader is told not to build it. Shipped as series `074`'s four units | 0.76.0 |
| 028 | [A third database, and the truth about the second](./accepted/028-a-third-database-and-the-truth-about-the-second.md) — **accepted 2026-12-03**, proposed the same day and accepted without amendment,, on the owner's direction to support an RDBMS such as PostgreSQL or MariaDB and his architectural idea of a module abstracting storage operations behind a per-database interface. **The idea is already this project's design** (`dialect.rs`, a 6-item per-backend surface), so the RFC proposes **a third implementation of it — MariaDB, `mariadb:11`** — rather than a redesign, **excludes MySQL on measured grounds**, and corrects `README.md`'s 15-release-old claim that PostgreSQL is *"not yet a supported configuration"*. **Everything load-bearing was verified against a real MariaDB 11.8.10 and `sqlx` 0.8's MySQL driver before the RFC was written** — the five `PE001`–`PE005` codes travel out of band and `sqlx` surfaces them, `BEFORE UPDATE OF <column>` is honoured, and `TEXT` cannot be a key column, which changes 12 primary keys and 30 foreign-key references. **Two figures in the previous scoping of this release were the architect's and are withdrawn in `§1.1`.** | `0.75.0` |
| 027 | [The upgrade an operator can actually follow](./accepted/027-the-upgrade-an-operator-can-actually-follow.md) — **accepted 2026-12-03**, proposed the same day and **accepted without amendment**, release-cycle entry criterion 1 for `0.74.0`, whose row was authorized the same day. **`0.73.0` gave an instance the ability to say which release it is, and the runbook that needed it gives an operator two instructions that both fail.** The first says to read the `version` field on the startup log line: measured on the released `0.73.0` binary with stdout redirected, **5** lines carry `ESC` bytes and `grep -c 'version=0.73.0'` returns **0**, because the subscriber colours its output whether or not anything is watching and `version` and `=` are each wrapped in escapes. The second points at a *Per-version notes* section that says it is for migrations warranting an operator's attention, says it is **empty**, holds **four** entries, and labels the newest *"(this release)"* — about `0.10.1`, **62** minor versions on. **All three questions are resolved in the document rather than carried**: `with_ansi(std::io::stdout().is_terminal())` with its one cost named, `NFR-REL-012` widening by **acceptance only**, and the section **retired** in favour of the CHANGELOG — decided on the audit finding that **16** of the **23** migrations postdate `0.10.1` and that the one warranting a note, `0018_remove_issue_position`, is already recorded in `0.38.0`'s own 94-line section. | 0.74.0 |
| 026 | [The instance that cannot say what it is](./accepted/026-the-instance-that-cannot-say-what-it-is.md) — **accepted 2026-12-01**, proposed the same day and **accepted without amendment**, release-cycle entry criterion 1 for `0.73.0`. **An installed peisear cannot tell you which release it is, and `upgrade-runbook.md:181` instructs the operator to read the CHANGELOG of every version they skip.** Measured on a real binary: `--version`, `--help`, `-V` and `-h` each **start a web server and bind a port** — exit 124 under a 6-second timeout, still serving, printing nothing — with **0** argument-parsing sites and **0** uses of `CARGO_PKG_VERSION` in the workspace. **The remedy is ordered on the harm rather than the convention**: the **startup log line** carries the version first, because a flag reports a binary somebody still has while the runbook needs the instance that is *running*; the two flags follow, printing and exiting `0` before a port is bound, and **an unrecognised leading-`-` argument is refused by name** rather than silently starting a server, which is today's real defect. Proposes `NFR-REL-012` and opens `§10.67`. **Four documentation defects in the same newcomer path ride with it**, including `first-run.md`'s `## Launch` section — duplicated content addressed to an audience nothing routes there, since all three install options land on that page and two of them have no `cargo` and a server already running. **`§6` decides the owner's database question rather than leaving it open**: no second container tag, no second archive set, no runtime selection — **the architect's own recommendation of a tag, withdrawn after verifying it against the philosophy**, because `RFC 021`'s four conditions already hold, because `NFR-REL-011` would make a published image a **fifth** walked path owing a PostgreSQL service forever, and because the realistic PostgreSQL operator already has data and there is no converter | 0.73.0 |
| 025 | [The password a user can change](./accepted/025-the-password-a-user-can-change.md) — **accepted 2026-11-27**, proposed and amended twice the same day. **`0.71.0` shipped half a remedy and said so in its own notes**: a user who thinks their password has been seen can end every session on every device, and then cannot stop whoever knows that password from signing straight back in. **Measured first**: `requirements.md` specifies password change or reset **nowhere** — no status, no phase, *password* appearing 13 times and never as a requirement to change one — and the product agrees, with 0 hits in `app.rs`'s 68 route registrations and 0 in `handlers/settings.rs`. So this is an **absence**, not a defect, which is why it proposes two requirements (`FR-AUTH-006`, `FR-AUTH-007`) before any mechanism. **And it proposes the mechanism for only one of them.** The change half needs nothing new: the existing Argon2 hasher, the current password re-asked (an open tab is otherwise a takeover), and `session_generation + 1` in the same transaction — which `0.71.0` built, since a change that leaves the old password's sessions alive is not a change. **Amended before acceptance on the owner's philosophy review**: the first draft revoked the acting session too and sent the user to `/login`, which inverts its own step 2 — the attacker it fears cannot supply the current password. Now every **other** session dies and this one is re-issued under the new generation, which is smaller as well as righter. **The reset half is recorded `Deferred` with three measured prerequisites**: **`FR-NTF-008` (P1) already requires this product to work with SMTP unconfigured**, and `§1.1` calls the relay *optional* in its own words, so a user told *"check your email"* on a mail-less instance waits forever — which fails the philosophy's second sentence worse than the absence does, and makes the prerequisite a consequence of an accepted requirement rather than a preference; **nothing here rate-limits anything** (0 hits for `rate_limit`/`governor` across every crate), and a reset endpoint without one is a mail cannon pointed at a stranger; and a correctly-hidden affordance leaves a locked-out user on a mail-less instance needing an operator action **that does not exist**. **This reversed the architect's own recommendation of the same morning** — *both halves, reset first* — and `§6` records that rather than dropping it | 0.72.0 |
| 024 | [The session that can be ended](./accepted/024-the-session-that-can-be-ended.md) — **accepted 2026-11-26**, proposed and amended the same day, with `0.71.0`'s row. **`FR-AUTH-003` is a P0 whose normative text the shipped product does not satisfy and whose status reads `Implemented`**: it requires that after logout *"protected routes are inaccessible with the prior credentials"*, and `logout` removes a cookie from the client's jar and nothing else — the same token replayed returns **200** on `/projects`, `/today` and `/api/search`, measured against `cfa45d9`, and stays valid for the rest of the **7 days** the TTL grants it. **It survived because the acceptance check verifies that the client forgot the credential, never that the credential stopped working.** The rule: *a credential is valid only if it was issued under the subject's current session generation*. The mechanism, **amended 2026-11-26 before acceptance** after the owner asked for it to be reviewed against his philosophy: **one integer column on `users`** — a session generation advanced by `logout`, carried in the claims and compared as two integers. **The withdrawn version compared the token's `iat` against a stored instant** (`§4.4`), and `§4.1` is why: `iat` is whole seconds, this repository already shipped `0021_updated_at_millisecond_precision.sql` to close exactly that window once, and reusing it here would have meant choosing between a replay inside the logout's own second and refusing a user who logs out and immediately logs back in. No table to prune, and compatible with a later per-device `jti`. **Its one user-visible consequence is named rather than discovered**: Log out ends that user's sessions everywhere. **It also records that release-cycle entry criterion 1 went unmet and unmentioned for six consecutive series**, `063`–`068`, all the architect's | 0.71.0 |
| 022 | [Absence is not error](./accepted/022-absence-is-not-error.md) — **accepted 2026-10-31**, closes `§10.51`. Of thirteen operator-facing environment variables, three refused to start on a bad value by name and **four discarded it silently and carried on with a default** — one of those four deciding whether the session cookie is marked `Secure`, another transport security for mail. Not a parsing problem but **two rules for one input class, the permissive half being the half that matters**. States one rule, applies it to the four, and says why it has no exceptions | 0.60.0 |
| 021 | [What “supported” means](./accepted/021-what-supported-means.md) — **accepted 2026-10-29**, owner's direction *“make PostgreSQL real”*. A second database backend whose operations documentation explains how to back it up and scale it, and whose getting-started documentation never mentions it; and an email channel whose seven environment variables appear in no operator-facing document. **Neither is a missing feature — both are a configuration the product can be run in and does not say it can be run in**, the same defect wearing two coats. States what makes a configuration *supported*, short enough to apply without interpretation, then applies it to the two that fail it | 0.59.0 |
| 020 | [The first thing it says](./accepted/020-the-first-thing-it-says.md) — **accepted 2026-10-15**, owner-raised while ruling on `§10.40`: *"Just design issue: Give user initialization wizard or warning etc."* **The startup refusal shipped separately** (`FIV-001` rounds 2–3, 0.53.0); this is the other half. Asks how much of the getting-started documentation exists because the product does not speak — a first run with no configuration asks five questions with working defaults and writes the `.env` it describes, so the file and the explanation cannot disagree. **Skipped entirely when configuration exists or stdin is not a terminal**, so a container never meets it. **Names its own alternative**: do nothing beyond the refusal, since everything here is improvement rather than repair | 0.58.0 |
| 017 | [The first five minutes](./accepted/017-the-first-five-minutes.md) — **accepted 2026-10-14**, owner-raised: *"the current installation on documentation was too poor for unskilled users."* **There is nothing to install** — zero assets on every release (re-measured 0.48 through 0.52), no `Dockerfile`, and `installation.md` is 48 lines about installing `rustc`. Prebuilt binaries and a container image remove barriers 1–2; **a generated-and-persisted `JWT_SECRET` removes 3 and 4 and closes a P0** — `config.rs:31`'s published literal is the key that signs sessions on any unconfigured instance, which left `NFR-SEC-004` `Divergent` (`§10.40`) — and the bind default moves to loopback with it. **The security half lands first**: making startup easier without it is a one-command start into that state | 0.53.0, [handoffs 046](./handoffs/046-the-first-five-minutes/README.md) |
| 019 | [What belongs in documentation](./accepted/019-what-is-in-the-repository.md) — **accepted 2026-10-12**. The owner's two parts: a link into the project's private working area is either **lack of documentation** (the claim depends on what only the private file says) or a **useless link** (the document already carries the substance). 137 occurrences repo-wide, but **83 of the 104 files are handoffs**, which are execution records — **inside documentation there are 19**, four of them not defects. Writes down what documentation is, and the rule for decisions: **stated once, in the document it governs, at a location the other mentions point to** | 0.51.0 |
| 018 | [The PostgreSQL backend](./accepted/018-the-postgresql-backend.md) — **accepted 2026-10-11**. The type boundary is ready (one `Pool` alias, zero compile-time `sqlx` macros, 137 runtime queries); the contracts are not (**11 triggers**, **8 `RAISE(ABORT)`** messages matched by prose). Reason settled by the owner as **server stability and security first, extensibility second** — none of them a scale claim, so no requirement is amended and SQLite stays the default. **Encryption is not a differentiator**: core PostgreSQL has no TDE either, and the real gap is that `docs/security/` never mentions data at rest. **Found while scoping it**: SQLite's whole-second `CURRENT_TIMESTAMP` is the optimistic-lock token, so it **does not advance between two writes in the same second** — verified directly, and scheduled first because the backend work would have masked it | P0/P0b at 0.50.0, backend 0.53–0.55 |
| 016 | [What peisear says it is](./accepted/016-what-peisear-says-it-is.md) — **accepted 2026-10-11**, owner-raised. The requirements call the distinguishing purpose keeping *"a project — and the people in it — sustainable"*; `README.md` says *"issue tracking"*, and the interface's own brand string is **"Issue Tracker"**, so the product never says its name. `README.md` mentions health, sustainability, privacy, `/today`, WIP and sprints **zero times each** — all shipped, two of them visible in the hero screenshot the README carries. The logo is a hearth with people around it; only the words disagree | 0.49.0 (brand + published one-liners), 0.50.0 (README) |
| 014 | [The identity newtype](./accepted/014-the-identity-newtype.md) — **accepted 2026-10-07**, `DEC-058`. Identity is a `String` and identity-ness lives in a variable's name; a type only a session can construct makes `NFR-PRIV-005`'s stronger reading satisfiable. **Not a security fix** — the boundary holds; what changes is that it cannot be broken by inattention | 0.43.0 |

RFC 015 closed at 0.45.0 and moved to `done/`: the clause landed at
0.44.0 and the control at 0.45.0, **`FR-DM-002` Met**. Its `§9` records the
two things implementation varied — the control sits on the issue page rather
than the calendar block, and its target is a date input rather than the
windowed `<select>` the RFC sketched.

RFC 011 closed at 0.33.0 and RFC 012 at 0.32.0; both moved to `done/`.

RFC 008 shipped in 0.29.0 and moved to `done/`.

## Proposed

Open for review. Design may still change.

- **[`RFC 047` — An accepted RFC takes errata, never scope](proposed/047-errata-not-scope.md)**
  — proposed 2026-12-26. One test: *does this edit change what anyone must
  do?* No, and it is errata and belongs in the accepted document; yes, and it
  is scope and needs a new RFC or a re-acceptance. **It amends `RFC 000`** and
  is a separate document because editing `RFC 000` would be the thing it
  forbids. Written after `RFC 045` took amendments to **nine of its twenty
  sections, plus two added outright, after the owner accepted it** — including
  a unit he had never read.

`RFC 046` was proposed 2026-12-26 and **withdrawn the same
day, before acceptance**, when the owner's *“verify carefully it matches my
fundamental philosophy”* struck its justification and its remedy; it is listed
under Archive and its surviving measurement is folded into `RFC 045`.
`RFC 045` was proposed 2026-12-26 and accepted the same day,
and is listed below. `RFC 044` was proposed 2026-12-24 and accepted the same day,
and is listed below. `RFC 038` was proposed 2026-12-14 and accepted the same day,
and is listed below. `RFC 037` was proposed 2026-12-13 and accepted the same day,
and is listed below. `RFC 036` was proposed 2026-12-12 and accepted the same day,
and is listed below. `RFC 034` and `RFC 035` were both proposed 2026-12-10 and both
accepted the same day, and are listed above; `RFC 030` was proposed 2026-12-05
and accepted the same day, and is listed above too.

`RFC 029` was proposed 2026-12-05 and accepted the same day, and is listed
above.

**`RFC 026`** was proposed 2026-12-01 and accepted the same day, and is
listed above.

**`RFC 025`** was proposed 2026-11-27 and accepted the same day, and is
listed above.

**`RFC 024`** was proposed, amended and accepted on 2026-11-26 and is listed
above; before it, `RFC 020` was the last document to pass through here,
accepted 2026-10-15.

**One thing to know before reading an empty section as a fact.** This section read *"None
today"* from **2026-10-14** (`c94d1e9`) for 43 days — interrupted for one day by `RFC 023` on 2026-11-11 — while
**`proposed/` did not exist at all**: the folder was created when `RFC 024`
was filed into it on 2026-11-26, and `RFC 024` `§6` records that finding.
**`git` does not track an empty directory**, so between `024` moving to
`accepted/` and `034` being filed on **2026-12-10** the folder was again
absent from the repository even though it existed on the architect's disk —
**and it has been absent again after every acceptance since.** On 2026-12-10
alone the folder appeared and vanished twice, because `034` and `035` were each
filed and accepted the same day. **This note is deliberately written without
tracking each transition**: the count would be stale within hours, and the fact
that matters does not change — five documents have passed through a folder that
has existed in the repository for a day in total. So *"the folder is the
source of truth for an RFC's state"* (**Layout**, above) cannot tell
*nothing is proposed* from *no folder* — the table above is what states it. **Whether a tracked placeholder
should hold the folder open is the owner's, since it is a file in a structure
he laid out; nothing here creates one.**

## Implemented

| ID | Title | Shipped in |
|----|-------|------------|
| 015 | [Rescheduling without a pointer](./done/015-rescheduling-without-a-pointer.md) — the one surface whose keyboard path left the screen. The clause landed at `0.44.0` and the control at `0.45.0`, **`FR-DM-002` Met**. **Its `§9` records the two things implementation varied**: the control sits on the issue page rather than the calendar block, and its target is a date input rather than the windowed `<select>` the RFC sketched | 0.45.0 |
| 013 | [The sprint record](./done/013-the-sprint-record.md) — *has handoffs*; `FR-SPR-004` protected **one of four inputs** to the figures it existed to protect, so a completed sprint drifted when a carried-over issue was finished later. The record is captured at completion (`DEC-054`) and reopen discards it (`DEC-053`) | 0.39.0 |
| 004 | [Direct manipulation](./done/004-direct-manipulation.md) — umbrella, **closed 2026-09-24**. Four of its five substeps shipped; **D-5 (issue list reorder) is retired by owner decision** rather than built — the sprint is the product's better answer to *what is next*, and requirement 10 makes the drag desktop-only. `ORD-001` removes the column it would have used | 0.25.0–0.36.0, closed 0.38.0 |
| 004d | [Direct manipulation — the calendar (D-3)](./done/004d-direct-manipulation-calendar.md) — *has handoffs*; the lock applies in full. Accepted carrying **one of the sketch's three actions** | 0.36.0 |
| 004c | [Direct manipulation — the sprint plan (D-4)](./done/004c-direct-manipulation-sprint-plan.md) — *has handoffs*; **the first substep with no optimistic lock to carry**; the sketch's keyboard binding withdrawn | 0.35.0 |
| 011 | [Browser verification](./done/011-browser-verification.md) — *has handoffs*; asked whether a headless browser was worth buying to test the shipped JavaScript. **Answer: no for the JavaScript, yes for the layout** — a category the RFC never considered, and where it found four defects in three days | 0.29.0–0.33.0 |
| 012 | [Touch target conformance](./done/012-touch-target-conformance.md) — *has handoffs*; `§33.2` amended twice (`DEC-049`, `DEC-050`), the guard corrected three times, and the named limit measured and removed | 0.31.0 (rule + 139 controls), 0.32.0 (every interactive element) |
| 004b | [Direct manipulation — the board (D-2)](./done/004b-direct-manipulation-board.md) — *has handoffs*; the drag already shipped, this brought its copy under the vocabulary check | 0.26.0 |
| 004a | [Direct manipulation — status change (D-1)](./done/004a-direct-manipulation-status.md) — *has handoffs*; two steps, the no-JS path first | 0.25.0 (step 1), 0.26.0 (step 2) |
| 010 | [Destructive-action confirmation](./done/010-destructive-action-confirmation.md) — *has handoffs*; closed external design §17.4 | 0.25.0 |
| 008 | [Explainability](./done/008-explainability.md) — *has handoffs*; closes `§10.4` **partially** — history deferred, one indicator narrowed on privacy grounds | 0.29.0 |
| 005 | [Quality consolidation](./done/005-quality-consolidation.md) — *has handoffs*; Phase E, fourteen sections, `QA-001`–`QA-021`. **Three commitments outlive it** — see its closing note | 0.22.0–0.28.0 |
| 003 | [Inbox refinements](./done/003-inbox-refinements.md) — *has handoffs*; **rewritten** before dispatch | 0.24.0 |
| 002 | [Calendar surfaces](./done/002-calendar-surfaces.md) — *has handoffs* | 0.23.0 |
| 001 | [Sprint planning page](./done/001-sprint-planning-page.md) — *has handoffs* | 0.22.0 — minus the capacity hint |
| 009 | [Team assignment and workload scope](./done/009-team-assignment-and-workload.md) — *has handoffs* | 0.22.0 |
| 006 | [i18n architecture and vocabulary guard](./done/006-i18n-architecture.md) — *has handoffs* | 0.21.0 |
| 007 | [0.20.0 compliance pass](./done/007-compliance-pass.md) | 0.20.0 |
| 000 | [RFC lifecycle policy](./done/000-rfc-lifecycle-policy.md) | policy in effect |

## Archive

Withdrawn or superseded.

| ID | Title | Target |
|---|---|---|
| 045 | [A database nobody resets](./archive/045-a-database-nobody-resets.md) — **Superseded by `RFC 048` 2026-12-27**, its central design choice reversed by `ISO-001`'s measurement; the finding and the measurements stand, the design chosen from them did not. Previously **accepted 2026-12-26** by the owner, *“Yes. Accepted.”*, proposed the same day and **unamended**; the `0.86.0` row was authorized earlier that day with *“verify carefully each of them matches my fundamental philosophy”*, and **that verification struck three of the architect's own claims and replaced the remedy before the document was written** (`§3`). | `0.86.0` |
| 046 | [A lock nobody takes](./archive/046-a-lock-nobody-takes.md) — **Withdrawn 2026-12-26**, the day it was proposed and **before it was accepted**. The owner answered *“Yes. However, verify carefully it matches my fundamental philosophy.”*, **and the verification struck the document's justification, its remedy and one of its own figures** — all four claims the architect's. It argued a production harm from rolling restarts and second containers while **`NFR-PERF-001` (P1, Implemented) puts horizontal scaling out of scope**; it offered a user-visible change that no supported deployment could ever see; it stated a rule for peisear and implemented it for **one backend of three**, excusing **SQLite, the default**, whose `sqlx` migration lock is a literal `Ok(())`; and its remedy — MariaDB locking code, `set_locking(false)`, a startup refusal and an error path — was **larger than the defect**, which is a test fixture calling `migrate()` once per test instead of once. **Its measurement survives and is why the file is kept**: `sqlx` asks MariaDB for a migration lock with a negative timeout, MariaDB refuses it with a *warning* rather than an error, and the `NULL` that says so is discarded. Folded into [`RFC 045`](./archive/045-a-database-nobody-resets.md) `§2.1`, `§4.2`, `§5.3` and `§8`. | — |

## Handoffs

A handoff is an optional implementation companion. It records **how to
implement and verify** a decision; the RFC records **what was decided
and why**. A handoff never overrides its RFC — if implementation
uncovers a design conflict, the RFC is amended first.

Handoffs have no lifecycle of their own. Their state is inherited from
the RFC number they are keyed to.

**The table below is not the source of truth, and measured on 2026-11-26 it
is not even complete**: it lists **41 directories, the highest numbered
`036`, while `rfcs/handoffs/` holds 75 — so 33 series, every one since
`036`, are absent from it**, including `069`. A series' own
`handoffs/NNN-slug/README.md` is what states its state, and `ROADMAP.md`'s
*What ships next* says which release it targets. **Whether this table should
be completed or retired as historical is the owner's**; nothing here does
either, and the finding is recorded rather than left for the next reader to
re-derive. It is the same class as `RFC 024` `§6`'s two: an index trusted
because nothing contradicts it.

| Directory | Governing RFC |
|---|---|
| [`handoffs/004d-direct-manipulation-calendar/`](./handoffs/004d-direct-manipulation-calendar/README.md) | 004d — active, target 0.36.0 |
| [`handoffs/004c-direct-manipulation-sprint-plan/`](./handoffs/004c-direct-manipulation-sprint-plan/README.md) | 004c — shipped 0.35.0 |
| [`handoffs/004b-direct-manipulation-board/`](./handoffs/004b-direct-manipulation-board/README.md) | 004b — historical, RFC implemented |
| [`handoffs/004a-direct-manipulation-status/`](./handoffs/004a-direct-manipulation-status/README.md) | 004a — historical, RFC implemented |
| [`handoffs/010-destructive-action-confirmation/`](./handoffs/010-destructive-action-confirmation/README.md) | 010 — historical, RFC implemented |
| [`handoffs/011-browser-verification/`](./handoffs/011-browser-verification/README.md) | 011 — historical, RFC implemented |
| [`handoffs/012-touch-targets/`](./handoffs/012-touch-targets/README.md) | 012 — historical, RFC implemented |
| [`handoffs/013-layout-defects/`](./handoffs/013-layout-defects/README.md) | **Not RFC-governed** — defects found by browser inspection |
| [`handoffs/014-vendored-assets/`](./handoffs/014-vendored-assets/README.md) | `DEC-051` — Tailwind and DaisyUI move out of two CDNs into `static/` |
| [`handoffs/016-privacy-coverage/`](./handoffs/016-privacy-coverage/README.md) | not RFC-governed — `NFR-PRIV-008`'s coverage, target 0.37.0 |
| [`handoffs/017-backlog-ordering/`](./handoffs/017-backlog-ordering/README.md) | **Not RFC-governed** — `PLAN-003`, the sprint-plan backlog's priority sort, target 0.38.0 |
| [`handoffs/018-issue-ordering/`](./handoffs/018-issue-ordering/README.md) | RFC 004 — `ORD-001` **retires substep D-5** and removes `position`; `ORD-002`/`ORD-003` follow on ordering defects it uncovered, target 0.38.0 |
| [`handoffs/019-capacity-integrity/`](./handoffs/019-capacity-integrity/README.md) | **Not RFC-governed** — `CAP-001`, the capacity overlap check is not atomic, target 0.38.0 |
| [`handoffs/020-read-then-write/`](./handoffs/020-read-then-write/README.md) | **Not RFC-governed** — `RACE-001`/`RACE-002`, four more check-then-write races `CAP-001` uncovered, target 0.39.0 |
| [`handoffs/021-static-is-public/`](./handoffs/021-static-is-public/README.md) | **Not RFC-governed** — `STATIC-001`, a document under the served `static/` directory; **blocks the 0.38.0 tag** |
| [`handoffs/022-sprint-membership/`](./handoffs/022-sprint-membership/README.md) | **Not RFC-governed** — `SPRINT-001`/`SPRINT-002`, changes that alter a completed sprint's record, target 0.39.0 |
| [`handoffs/023-sprint-reopen/`](./handoffs/023-sprint-reopen/README.md) | `DEC-053` — `SPRINT-003`, reopening a completed sprint; **superseded by `SPRINT-004`**, design still normative |
| [`handoffs/0013-the-sprint-record/`](./handoffs/0013-the-sprint-record/README.md) | RFC 013 / `DEC-054` — `SPRINT-004`, capture at completion and discard on reopen, target 0.39.0 |
| [`handoffs/024-requirement-status-audit/`](./handoffs/024-requirement-status-audit/README.md) | **Not RFC-governed** — `REQ-001`, what the record claims against what the code does, target 0.40.0 |
| [`handoffs/025-noticed-and-deferred/`](./handoffs/025-noticed-and-deferred/README.md) | **Not RFC-governed** — `PERF-001` and `GATE-001`, two items found during other work, target 0.40.0 |
| [`handoffs/026-plan-filter-overflow/`](./handoffs/026-plan-filter-overflow/README.md) | **Not RFC-governed** — `LAYOUT-010`, the plan page's filter selects; **holds a red gate**, target 0.40.0 |
| [`handoffs/027-p0-guard-and-statistics/`](./handoffs/027-p0-guard-and-statistics/README.md) | **Not RFC-governed** — `CAL-004` and `PERF-002`, from `REQ-001` and `PERF-001`, target 0.40.0 |
| [`handoffs/028-assignee-badge/`](./handoffs/028-assignee-badge/README.md) | **Not RFC-governed** — `LAYOUT-011`, a display name overflowing a 1280 px desktop, target 0.40.0 |
| [`handoffs/029-fixture-branches/`](./handoffs/029-fixture-branches/README.md) | **Not RFC-governed** — `GATE-002`, `§10.32`'s known branches, target 0.40.0 |
| [`handoffs/030-focus-and-colour/`](./handoffs/030-focus-and-colour/README.md) | **Not RFC-governed** — `A11Y-001`, two P1 requirements whose status says nothing, target 0.41.0 |
| [`handoffs/031-focus-defects/`](./handoffs/031-focus-defects/README.md) | **Not RFC-governed** — `A11Y-002` and `A11Y-003`, defects `A11Y-001` measured, target 0.41.0 |
| [`handoffs/032-a-notification-that-cannot-fire/`](./handoffs/032-a-notification-that-cannot-fire/README.md) | **Not RFC-governed** — `NTF-001`, a preference row for a notification with no emitter, target 0.41.0 |
| [`handoffs/033-published-documentation/`](./handoffs/033-published-documentation/README.md) | `DEC-057` — `DOCS-001`, `docs/` as an mdbook site on Pages, target 0.41.0 |
| [`handoffs/034-reach-after-navigation/`](./handoffs/034-reach-after-navigation/README.md) | **Not RFC-governed** — `A11Y-006`, `NFR-A11Y-011`'s skip link, target 0.42.0 |
| [`handoffs/035-non-text-contrast/`](./handoffs/035-non-text-contrast/README.md) | **Not RFC-governed** — `A11Y-007`/`A11Y-008`, `NFR-A11Y-010` at 3:1, target 0.42.0 |
| [`handoffs/036-status-drift/`](./handoffs/036-status-drift/README.md) | **Not RFC-governed** — `REQ-003`, whether a stale requirement status is mechanically detectable, target 0.43.0 |
| [`handoffs/0014-the-identity-newtype/`](./handoffs/0014-the-identity-newtype/README.md) | RFC 014 / `DEC-058` — `PRIV-002`, identity becomes a type, target 0.43.0 |
| [`handoffs/015-mobile-completion/`](./handoffs/015-mobile-completion/README.md) | **Not RFC-governed** — closing `NFR-A11Y-006`, unverified since Phase E |
| [`handoffs/008-explainability/`](./handoffs/008-explainability/README.md) | 008 — historical, RFC implemented |
| [`handoffs/003-inbox-refinements/`](./handoffs/003-inbox-refinements/README.md) | 003 — historical, RFC implemented |
| [`handoffs/002-calendar-surfaces/`](./handoffs/002-calendar-surfaces/README.md) | 002 — historical, RFC implemented |
| [`handoffs/001-sprint-planning-page/`](./handoffs/001-sprint-planning-page/README.md) | 001 — historical, RFC implemented |
| [`handoffs/005-quality-consolidation/`](./handoffs/005-quality-consolidation/README.md) | 005 — historical, RFC implemented |
| [`handoffs/009-team-assignment-and-workload/`](./handoffs/009-team-assignment-and-workload/README.md) | 009 — historical, RFC implemented |
| [`handoffs/006-i18n-architecture/`](./handoffs/006-i18n-architecture/README.md) | 006 — historical, RFC implemented; `COPY-001` outstanding |
| [`handoffs/007-compliance-pass/`](./handoffs/007-compliance-pass/README.md) | 007 — historical, RFC implemented |

## Conventions

- Filenames are `NNN-slug.md`, zero-padded to **three digits**.
- Numbers are assigned at creation, are stable forever, and are never
  reused — a withdrawn number stays withdrawn.
- Moving a file between folders is what changes its state. Update the
  `Status` field and this index in the same change, and sweep inbound
  links (`grep -rn 'NNN-slug' rfcs ROADMAP.md docs`).
- **The next free number when opening an RFC is derived from the folders,
  not stated here.** *(This line used to name one — it went stale twice,
  once by sixteen numbers, and that is how `RFC 024` came to be filed
  first as `023`, a number spent on the branching policy withdrawn into
  `DEC-060` on 2026-11-11. `023` is spent with no file anywhere.)*

## What an RFC is for

- **Capture decisions before they're forgotten.** A discussion in chat
  ends; an RFC stays.
- **Hand work off cleanly.** The implementer reads it and can start
  without re-deriving the rationale.
- **Surface unknowns.** "Open questions" is a real section. If the
  implementer hits one, they escalate rather than deciding.

## Template

Two shapes — pick by scale, not formality.

### Lightweight (the default)

```markdown
# RFC NNN: Title

**Status**: Proposed
**Target**: <version>
**Related spec sections**: §X.Y
**Last updated**: YYYY-MM-DD

## Summary
One paragraph. What changes and why now.

## Design
Routes, schema, components, data flow. Concrete enough to begin.

## Out of scope
What is deliberately excluded, and where it lives instead.

## Open questions
Numbered. Each names the options and a default-if-no-decision.

## References
```

### Detailed

Add **Background**, **Requirements**, **Test plan**, and **Security &
privacy considerations**. Trigger the detailed shape when the change
crosses a crate boundary, involves a migration, touches the §11.5
privacy boundary or the §21.4 optimistic lock, or adds a public
surface (URL, endpoint, exported helper).

## Language

English, matching the rest of the repository. Code, SQL, and schema
fragments use the language of the artefact.
