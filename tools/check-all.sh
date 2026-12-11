#!/usr/bin/env bash
# Runs the same checks as GitHub CI (Linux, macOS, WSL). From the repository root: bash tools/check-all.sh
cd "$(dirname "$0")/.." || exit 1
root=$(pwd); failed=()
run() { name=$1; dir=$2; shift 2; echo; echo "=== $name ==="
  (cd "$root/$dir" && "$@") && echo "OK: $name" || { failed+=("$name"); echo "FAILED: $name"; }; }
for f in .github/workflows/ci.yml .github/workflows/pages.yml src/rust/Cargo.toml src/python/pyproject.toml site/package.json docs/README.md README.md; do
  [ -e "$f" ] || { echo "MISSING: $f"; failed+=("missing $f"); }; done
if [ -d .git ]; then fmt=$(git rev-parse --show-object-format)
  [ "$fmt" = sha1 ] || { echo "WARNING: git object format is $fmt, GitHub needs sha1 (docs/troubleshooting.md)"; failed+=("git $fmt"); }; fi
run "rust: format (fixes files)" src/rust cargo fmt
run "rust: clippy" src/rust cargo clippy --workspace --all-targets -- -D warnings
run "rust: tests" src/rust cargo test --workspace
run "python: install" src/python uv sync --locked
run "python: ruff" src/python uv run ruff check .
run "python: tests" src/python uv run pytest
run "site: install" site npm ci
run "site: build" site npm run build
echo; if [ ${#failed[@]} -eq 0 ]; then echo "ALL CHECKS PASSED. Safe to push."; else echo "FAILED: ${failed[*]}"; exit 1; fi
