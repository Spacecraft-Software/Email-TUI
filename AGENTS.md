# Agent guide

nitidus is a terminal mail client. It runs Himalaya 3's own commands in-process and reads their
`--json` output (`src/mail.rs`), on a worker thread so the screen never waits on the network
(`src/worker.rs`). The screen is a set of components that own their state and draw themselves
(`src/ui/`), and `src/app.rs` routes keys and worker answers between them. `nitidus demo` runs
against fake accounts and a local SMTP sink, so nothing needs a real login. Run `just ci` before
handing off a change; `just fmt` applies nightly rustfmt and rumdl.

Before starting, read the [roadmap](docs/roadmap.md) for the item you are working on and the
[decisions](docs/decisions/README.md) behind the design. Builds need
`CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` until early December 2026
([decision 4](docs/decisions/0004-crate-age-override.md)).

Read the convention that applies to the task:

- [Code](docs/conventions/code.md): layout, ordering, imports, and function and module size.
- [UI](docs/conventions/ui.md): look, color, components, and how screens are checked.
- [Mail](docs/conventions/mail.md): how nitidus talks to Himalaya and treats mail as input.
- [Testing](docs/conventions/testing.md): where tests go and what they may touch.
- [Docs](docs/conventions/docs.md): what comments and rustdoc should say.
- [Commits](docs/conventions/commits.md): how changes are shaped and described.
- [Dependencies](docs/conventions/dependencies.md): versions, licenses, and tool configuration.
- [Writing](docs/conventions/writing.md): prose in Markdown, commit bodies, and PRs.

## Working here

- Make each independent review unit its own change.
- GitHub Actions are locked in `.github/workflows/actions.lock`. After changing any `uses:`, run
  `gh actions-lock` and commit both files. See [GitHub Actions](docs/github-actions.md). Never edit
  or delete the lockfile by hand.
- Fix warnings at their source. Suppress a lint only with `#[expect(lint, reason = "...")]`.
- Show visible changes as recordings: add or update a tape in `tapes/`, run `just tape <name>`, and
  share the GIF or MP4 from `target/screens/`. Only
  [site media](docs/decisions/0003-demo-and-recordings.md) get LFS pointers.
- Delete a roadmap item in the change that lands it, and add any bug found along the way. Keep
  status and process notes out of the repository.
- Record a design choice that would surprise a newcomer as a decision in `docs/decisions/`.
- When feedback establishes a reusable rule, add it to the convention file that owns it, with its
  reason. Keep this file as the map.
- Local, machine-specific instructions may live in an ignored `AGENTS.override.md`. Read it if it
  exists.

## Upstream fixes: monthly review

This repository is a hard fork of <https://github.com/joshka/nitidus>. Upstream changes
are never merged wholesale, and nothing is sent upstream without the maintainer's
authorization (Steelbore Standard §6.4).

Review upstream once a month:

1. Fetch it: `git fetch --no-tags https://github.com/joshka/nitidus main`.
2. List what is new since the last reviewed commit below:
   `git log --oneline <last-reviewed>..FETCH_HEAD`.
3. Pick security fixes, data-loss fixes, and mail-sync fixes. Leave features and
   refactors unless the maintainer asks for them.
4. On a branch, run `git cherry-pick -x <commit>` for each one, so the message names its
   source. The new commits must be signed (§6.3). Run the tests, then open a pull request
   in this repository.
5. In the same pull request, update the two lines below, even when nothing was picked.

- Last reviewed commit: `3dac9fd7f69edeb1026b7bd604a83b26444f08bf` (upstream 2026-12-28)
- Last review date: 2026-12-31 (fork point; next review due 2027-01-31)
