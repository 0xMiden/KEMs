# Miden fork maintenance

`0xMiden/KEMs` is a fork of [`RustCrypto/KEMs`](https://github.com/RustCrypto/KEMs).
It keeps two long-lived branches:

| Branch   | Role                                                                   |
|----------|------------------------------------------------------------------------|
| `master` | Exact mirror of `RustCrypto/KEMs:master`. Never commit here directly. |
| `miden`  | Default branch. Miden's changes, always rebased on top of `master`.   |

## Rules

1. `master` is only ever written by the sync workflow
   (`.github/workflows/repo-sync.yml`), which fetches `RustCrypto/KEMs:master`
   and force-pushes it to `master` with `REPO_SYNC_TOKEN` every 15 minutes
   (no-op exit when `master` already matches upstream, which needs no token).
   Upstream fixes to crates, dependencies and CI therefore reach the fork with
   no pull requests of ours.
2. `miden` must remain a **linear** series of commits on top of `master`:
   `master` is always an ancestor of `miden`, and `master..miden` contains no
   merge commits. `.github/workflows/miden-rebase.yml` enforces this on every
   push to `miden` and every pull request targeting it.
3. Because `miden` is rebased, always land work with **Rebase and merge** or
   **Squash and merge**; never use a merge commit.
4. To follow upstream, rebase `miden` onto the mirror, then push with
   `--force-with-lease`:

   ```sh
   git fetch origin
   git switch miden
   git rebase origin/master
   git push --force-with-lease origin miden
   ```

   Any merge conflicts come from Miden-owned commits touching files upstream
   also changed. Prefer adding new files (e.g. `.github/zizmor.yml`) and
   avoiding cosmetic edits to upstream-owned files (including most
   `.github/workflows/*.yml`) so the rebase stays conflict-free.

## Crate names

The crates Miden consumes are published under `miden-` prefixed names so they
do not collide with the upstream crates on crates.io:

| Package name            | Directory          | Current version     | Release tag example                  |
|-------------------------|--------------------|---------------------|--------------------------------------|
| `miden-ml-kem`          | `ml-kem/`          | `0.3.8+miden.2`     | `miden-ml-kem/v0.3.8+miden.2`        |
| `miden-module-lattice`  | `module-lattice/`  | `0.2.7+miden.2`     | `miden-module-lattice/v0.2.7+miden.2` |

Directories keep their upstream names (`ml-kem/`, `module-lattice/`) on
purpose: renaming them would conflict with every upstream change inside the
crate on each rebase. The Rust lib names follow the package names:
`miden_ml_kem` and `miden_module_lattice`.

The other upstream crates (`dhkem`, `frodo-kem`, `hqc-kem`, `sntrup-kem`,
`x-wing`) are not published by Miden and are kept only for upstream parity;
upstream's own `.github/workflows/publish.yml` still handles their tags.

## Versioning

Miden tracks upstream releases by publishing every Miden build of a crate
under the upstream release triple plus a Miden revision as semver build
metadata:

    <upstream major>.<upstream minor>.<upstream patch>+miden.<n>

Examples: upstream `ml-kem` 0.3.8 → `miden-ml-kem` `0.3.8+miden.1`,
`0.3.8+miden.2`, …; upstream `module-lattice` 0.2.7 → `miden-module-lattice`
`0.2.7+miden.1`, …; an upstream pre-release `0.4.0-rc.1` → `0.4.0-rc.1+miden.1`.

Rules:

- `n` starts at 1 for each upstream release and increments for each Miden-only
  patch cut from that upstream release line. When upstream moves to a new
  release, the triple follows upstream and `n` restarts at 1.
- Versions are immutable on crates.io: bump `n` rather than republishing.
- Update `version` in `ml-kem/Cargo.toml` and/or `module-lattice/Cargo.toml`,
  then refresh `Cargo.lock` and `ml-kem/checkct/Cargo.lock`
  (`cargo check --workspace --all-features` and
  `cargo metadata --manifest-path ml-kem/checkct/Cargo.toml`) — the release
  workflows run `--locked`.
- `miden-ml-kem`'s dependency `miden-module-lattice = { version = "0.2.7",
  path = "../module-lattice" }` keeps the plain upstream triple: semver
  requirements ignore build metadata, so `^0.2.7` matches `0.2.7+miden.N`.
  Refresh it only when the upstream triple itself moves.
- `.github/actions/release-crates` rejects any selected package whose version
  does not match `<triple>+miden.<n>` (pre-release triples allowed), so a
  bare upstream version cannot be released by accident.

Why this shape:

- Cargo and crates.io only accept `MAJOR.MINOR.PATCH[-pre][+build]`; a fourth
  dot (`0.2.7.1`) is rejected by cargo itself.
- crates.io accepts build metadata and keys versions by the full string
  (`openssl-src` publishes `300.5.0+3.5.0`, …), and `cargo info pkg@version`
  accepts the `+miden.N` spec.
- Requirements ignore build metadata (`^0.3.8` and `=0.3.8` match every
  `0.3.8+miden.N`), while Cargo's `semver::Version` derives `Ord` over the
  build field with numeric-aware comparison, so `cargo update` and dependency
  resolution prefer `+miden.2` over `+miden.1`. Tools that compare precedence
  only (Dependabot, Renovate, `semver::Version::cmp_precedence`) treat two
  Miden builds as equal, and exact build pinning comes from `Cargo.lock`, not
  from a manifest requirement.
- The hyphenated form (`0.2.7-miden.1`) is avoided: pre-releases sort below
  the upstream release and are excluded from `^0.2.7` requirements.

Note that a release cut from `miden` is based on upstream `master`, which
currently sits 22 commits past the `ml-kem/v0.3.8` tag: `0.3.8+miden.N` means
"upstream 0.3.8 line plus the upstream commits in this mirror", not the exact
0.3.8 tag contents.

## Releasing

The release tooling mirrors miden-vm's `workspace-release` action and its
`workspace-publish` / `workspace-dry-run` workflows:

- `.github/workflows/release-dry-run.yml` runs on every push to `miden` and
  every PR targeting it (and on `workflow_dispatch`): it packages and verifies
  the two Miden-owned crates with `cargo publish --workspace --dry-run` and no
  registry credentials.
- `.github/workflows/release.yml` is the release path (`workflow_dispatch`):
  - `verify-packages` re-runs the dry-run in a job with `contents: read` only
    and no OIDC access, so package builds never see a publication token;
  - `publish` runs in the `release` environment with `id-token: write`,
    exchanges the OIDC token via `rust-lang/crates-io-auth-action` (crates.io
    trusted publishing), revalidates that `miden` still points at the
    dispatched commit, and uploads the crates (`--no-verify`, index
    propagation wait, dependency order: `miden-module-lattice` before
    `miden-ml-kem`);
  - `tag-release` then creates the `miden-ml-kem/v<version>` /
    `miden-module-lattice/v<version>` tags (e.g. `miden-ml-kem/v0.3.8+miden.1`)
    and GitHub releases for what was actually uploaded.

Both workflows delegate to `.github/actions/release-crates`, adapted from
miden-vm's `.github/actions/workspace-release`: `mode` (`dry-run`/`publish`),
`packages` (empty selects the two Miden crates; any other workspace package
is rejected), `allow_existing` (skip versions already on crates.io, for
resuming a partial publish) and `token`. It also validates that each selected
version follows the `<upstream>+miden.<n>` scheme described above.

One-time setup for the crates.io side:

1. Both crate names are already taken by `0.0.0` placeholder releases
   (`miden-ml-kem`, `miden-module-lattice`), which is what lets crates.io
   accept trusted-publisher configuration for them.
2. For each crate, add a trusted publisher on crates.io: repository
   `0xMiden/KEMs`, workflow `.github/workflows/release.yml`, environment
   `release`.
3. Create the `release` environment in the repository settings and give it
   required reviewers, so the `publish` job waits for approval.

## CI and workflow linting

`.github/workflows/workflow-lint.yml` runs
[`argumentcomputer/ci-workflows`' `lint-workflows` action](https://github.com/argumentcomputer/ci-workflows/blob/main/.github/actions/lint-workflows/action.yml)
(actionlint + shellcheck, pinact, zizmor) over the repository's workflows.

The upstream-owned workflows still trip every one of those linters (moving
action refs, missing `permissions:` blocks, `if: false` jobs, an unpinned
checkout in `mutation-testing.yml`, ...). Fixing them in the fork would be
overwritten on the next sync of `master` and would conflict on every rebase of
`miden`, so instead they are exempted by configuration, and only Miden-owned
workflows (`repo-sync.yml`, `miden-rebase.yml`, `workflow-lint.yml`) are held to
the lint:

- `.github/zizmor.yml` ignores the inherited findings per rule and file name.
- `.github/actionlint.yaml` ignores the inherited `if: false` and SC2053
  findings.
- `.github/pinact.yaml` restricts pinact to the Miden-owned workflows and to
  skip `argumentcomputer/ci-workflows`, which publishes no tags
  (its action is pinned to a commit on `main`).

When adding a Miden-owned workflow, add it to `.github/pinact.yaml`'s `files`
list, pin every `uses:` to a full commit SHA with a `# <tag>` comment, give the
workflow (or each job) an explicit minimal `permissions:` block, and set
`persist-credentials: false` on checkout steps. Then check locally before
pushing:

```sh
actionlint                                 # with .github/actionlint.yaml
pinact run --check --verify-comment        # needs a GH token in GH_TOKEN
zizmor .                                   # honors .github/zizmor.yml
```

## Files Miden edits inside upstream-owned code

Rebasing `miden` onto a newer `master` replays these edits over upstream, so
they are the places conflicts can appear:

- `push` triggers of the crate and workspace workflows (`miden` instead of
  `master`).
- `.github/workflows/hqc-kem.yml`: `require-binsec-cache: false` and
  `timeout-minutes: 45`, because the fork starts with a cold BINSEC cache.
- `.github/workflows/mutation-testing.yml`: `miden-ml-kem` /
  `miden-module-lattice` package names.
- `Cargo.toml` workspace `[patch.crates-io]` entries, per-crate manifests,
  `ml-kem/README.md`, `module-lattice/README.md` and this repository's
  `README.md`.
- `.github/dependabot.yml` is removed: upstream's Dependabot covers the
  dependencies, and a fork copy would only file duplicate pull requests
  against `miden`.

## Repository settings

Applied:

1. **Default branch** → `miden`
   (`gh repo edit 0xMiden/KEMs --default-branch miden`).
2. **Ruleset `miden`** (id 30709583, active, targets `refs/heads/miden`):
   - blocks deletion and non-fast-forward pushes (`deletion`,
     `non_fast_forward`);
   - requires linear history (no merge commits on `miden`);
   - requires pull requests with at least one approval, dismisses stale
     reviews on push, requires all review threads resolved, and only allows
     squash and rebase merges;
   - requires the status checks `miden is rebased on master`,
     `Lint workflows`, `release-dry-run`, `clippy`, `doc`, `rustfmt`,
     `test (ubuntu-latest, stable)` and `test (ubuntu-24.04-arm, stable)`,
     with the branch required to be up to date;
   - bypass actors: the maintainer user `huitseeker` and organization admins,
     so the rebased `miden` branch can still be force-pushed after rebasing
     onto `master`. Drop the bypass list if rebases should go through pull
     requests instead.
3. **Ruleset `master-mirror`** (id 30709701, active, targets
   `refs/heads/master`): blocks deletion and force-pushes, bypassable by the
   maintainer user `huitseeker` (the owner of the current `REPO_SYNC_TOKEN`)
   and organization admins. If the sync moves to a bot identity (GitHub App or
   machine user), add that identity to the bypass list; the REST API rejects
   the GitHub Actions integration (`15368`) as a bypass actor here, which is
   why the sync uses `REPO_SYNC_TOKEN` rather than `GITHUB_TOKEN`.
4. **Dependabot**: `.github/dependabot.yml` is removed, so version updates
   are off and Dependabot files no pull requests against `miden`; Dependabot
   alerts stay enabled and automated security fixes are off.
5. **Secret `REPO_SYNC_TOKEN`**: a fine-grained PAT (`Contents: read and write`
   and `Workflows: read and write`, scoped to `0xMiden/KEMs`). `gh repo sync`
   is not used because its merge-upstream API rejects fine-grained PATs
   scoped to the fork with `HTTP 403: Resource not accessible by personal
   access token`; the workflow force-pushes `master` over git instead. On
   failure it annotates the run, writes the recovery steps and a token
   permission probe to the job summary, and opens (or comments on) a
   `chore: manual sync of master from RustCrypto/KEMs required` issue.
   `GITHUB_TOKEN` is the fallback when the secret is unset, but it cannot
   push upstream changes under `.github/workflows/`. Rotate the PAT before
   it expires. `gh workflow run repo-sync.yml -f probe=true` probes the
   token's Contents and Workflows write access on demand (creates and
   deletes a throwaway ref and branch) without touching `master`.
6. **`release` environment** (Settings → Environments): required reviewers
   `huitseeker`, `Al-Kindi-0` and `bobbinth` (any one approval releases the
   `publish` job), `prevent_self_review` off so the dispatcher can approve,
   and a custom deployment branch policy allowing only the `miden` branch.

Still required:

1. **Actions → General → Workflow permissions**: "Read repository contents
   and packages permissions" (already set; workflows grant themselves write
   permissions per job). `allowed_actions` is `all`; if an allowlist is
   preferred, allow `actions/*`, `RustCrypto/*`, `dtolnay/rust-toolchain`,
   `argumentcomputer/ci-workflows`, `raven-actions/actionlint`,
   `suzuki-shunsuke/pinact-action`, `zizmorcore/zizmor-action`.
2. **crates.io trusted publishers** for `miden-ml-kem` and
   `miden-module-lattice`: repository `0xMiden/KEMs`, workflow
   `.github/workflows/release.yml`, environment `release`. Both names are
   reserved on crates.io by `0.0.0` placeholder releases, so trusted
   publishing can be configured straight away; the first real version can be
   published from `.github/workflows/release.yml` without an API token.
