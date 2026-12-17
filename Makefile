MODULE ?= 01_hello_basics

.PHONY: help run test lint fmt fmt-check clean new

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2}'

run: ## Run one exercise: make run MODULE=02_types_and_functions
	cargo run --bin $(MODULE)

test: ## Run every test in the workspace
	cargo test --workspace

lint: ## Clippy with warnings denied
	cargo clippy --workspace --all-targets -- -D warnings

fmt: ## Format the whole workspace
	cargo fmt --all

fmt-check: ## Fail if anything is unformatted
	cargo fmt --all -- --check

clean: ## Remove build artifacts
	cargo clean