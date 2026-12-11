# Short commands for common tasks. Run `make help`.
.DEFAULT_GOAL := help
check: ## Run every CI check locally (same as tools/check-all.sh)
	bash tools/check-all.sh

.PHONY: check help test test-rust test-python lint fmt wavesim netlist-lab site

help: ## List the available commands
	@grep -E '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-14s %s\n", $$1, $$2}'

test: test-rust test-python ## Run all tests

test-rust: ## Run the Rust tests
	cd src/rust && cargo test --workspace

test-python: ## Run the Python tests
	cd src/python && uv sync && uv run pytest

lint: ## Lint and format-check Rust and Python
	cd src/rust && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings
	cd src/python && uv run ruff check .

fmt: ## Format Rust code
	cd src/rust && cargo fmt

wavesim: ## Run the live GPU wave simulation
	cd src/rust && cargo run -p wavesim --release

netlist-lab: ## Start the ngspice reference tool on http://localhost:8000
	python3 tools/netlist-lab/server.py

site: ## Build the project website
	cd site && npm ci && npm run build
