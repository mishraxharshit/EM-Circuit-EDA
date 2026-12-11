# Troubleshooting

Problems that already happened in this project, and the fix. Run `tools/check-all.ps1`
(Windows) or `bash tools/check-all.sh` (Linux, macOS, WSL) before every push; it runs the
same checks as GitHub CI.

## Push fails: "the receiving end does not support this repository's hash algorithm"

**Cause:** your local Git created the repository with SHA-256 object names. GitHub accepts
only SHA-1. The signs: `git rev-parse --show-object-format` prints `sha256`, and commit IDs
are 64 characters long instead of 40.

**Fix:**
1. `git config --global init.defaultObjectFormat sha1`
2. Make a new empty folder, run `git init -b main --object-format=sha1` there, and check
   that `git rev-parse --show-object-format` prints `sha1`.
3. Copy the project files in (not the old `.git` folder), then commit and push.
4. If your Git still insists on SHA-256, use GitHub Desktop or the GitHub website upload.

## CI fails at "Run actions/checkout": "couldn't find remote ref"

**Cause:** the workflow points to a commit GitHub does not have. With a 64-character ID this
is the SHA-256 problem above. Otherwise the history was rewritten (`--force`, `--amend`)
after the run was queued.

**Fix:** fix the repository as above, push a new commit, and ignore runs of the old commit.
Do not press "Re-run" on them.

## No workflow runs at all

Check, in this order:
1. On GitHub, `.github/workflows/ci.yml` is visible at the **top level** of the repository
   (not inside another folder).
2. The branch you pushed is `main` or `master` (both trigger the workflows).
3. Settings, Actions, General: actions are allowed.
4. Start a run by hand: Actions, pick the workflow, **Run workflow**.

## GitHub Pages: build passes but the site is not published

Settings, Pages, Source must be **GitHub Actions**. The repository must be public on a free
plan. The site address is `https://<user>.github.io/<repository>/`.

## I found a security problem

Do not open a public issue. Follow [SECURITY.md](../SECURITY.md).

## Rust: `cargo fmt --check` fails in CI

Run `cargo fmt` in `src/rust`, commit the result.
