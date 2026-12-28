# Miden fork maintenance

`0xMiden/KEMs` is a fork of [`RustCrypto/KEMs`](https://github.com/RustCrypto/KEMs).
It keeps two long-lived branches:

| Branch   | Role                                                                   |
|----------|------------------------------------------------------------------------|
| `master` | Exact mirror of `RustCrypto/KEMs:master`. Never commit here directly. |
| `miden`  | Default branch. Miden's changes, always rebased on top of `master`.   |

## Rules

1. `master` is only ever written by the sync workflow
   (`.github/workflows/repo-sync.yml`), which hard-resets it to
   `RustCrypto/KEMs:master` every 15 minutes. Upstream fixes to crates,
   dependencies and CI therefore reach the fork with no pull requests of ours.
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

## Repository settings required

These are settings, not files; they must be applied in the GitHub UI or with
`gh`:

1. **Default branch** → `miden`
   (`gh repo edit 0xMiden/KEMs --default-branch miden`).
2. **Secret** `REPO_SYNC_TOKEN`: a fine-grained PAT or GitHub App installation
   token with `Contents: read and write` **and `Workflows: read and write`**
   (plus `Issues: read and write` for the failure issue). Upstream regularly
   touches `.github/workflows/`, and `GITHUB_TOKEN` is not allowed to push
   workflow files; without this secret the sync still runs on the default
   token and opens an issue when it hits that case.
   If a GitHub App is used, store its id and key as `APP_ID` /
   `APP_PRIVATE_KEY` and mint the token with a pinned
   `actions/create-github-app-token` step instead of storing a long-lived PAT.
3. **Actions → General → Workflow permissions**: "Read repository contents
   and packages permissions" (workflows grant themselves write permissions per
   job). If an allowlist is preferred, allow `actions/*`,
   `RustCrypto/*`, `dtolnay/rust-toolchain`, `argumentcomputer/ci-workflows`,
   `raven-actions/actionlint`, `suzuki-shunsuke/pinact-action`,
   `zizmorcore/zizmor-action`.
4. **Ruleset on `miden`**: require a pull request, require the status checks
   (`Workspace`, the per-crate suites, `miden is rebased on master`,
   `Lint workflows`), and forbid merge commits if possible. Because rebasing
   `miden` rewrites it, either allow force pushes for maintainers (bypass
   list) or perform the rebase through a PR from another branch.
5. **Ruleset on `master`**: forbid direct human pushes (so it stays a mirror),
   allow force pushes **only** for the identity behind `REPO_SYNC_TOKEN`, and
   disallow deletion.
6. **Dependabot**: the fork's `.github/dependabot.yml` is inherited from
   upstream and will open cargo/actions PRs against `miden` that duplicate
   upstream's own; consider disabling Dependabot on the fork or keeping only
   the `github-actions` ecosystem entry for Miden-owned workflows.
