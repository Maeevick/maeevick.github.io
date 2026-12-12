TAILWIND_VERSION := v4.3.5
SITE_ROOT := target/site
DIST := target/dist
ADDRESS ?= 127.0.0.1:8080
SITE := ./target/release/site

export LEPTOS_TAILWIND_VERSION := $(TAILWIND_VERSION)

.DEFAULT_GOAL := help
.PHONY: help dev build dist serve preview fmt fmt-check lint test check clean

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "} {printf "  %-10s %s\n", $$1, $$2}'

dev: ## Edit with live reload (renders on request, not the deployed files)
	cargo leptos watch

build: ## Build the server binary, the islands' wasm and the css, optimised
	cargo leptos build --release

dist: build ## Generate and finalize the static site, published in target/dist
	$(SITE) generate
	rm -rf $(DIST)
	cp -R $(SITE_ROOT) $(DIST)
	rm -f $(DIST)/pkg/*.d.ts

serve: ## Serve target/dist like github pages, at ADDRESS
	$(SITE) serve $(DIST) $(ADDRESS)

preview: dist serve ## Build the static site, then serve it

fmt: ## Format the code
	cargo fmt

fmt-check: ## Fail on unformatted code
	cargo fmt --check

lint: ## Fail on any clippy warning, server and browser sides
	cargo clippy --features ssr --all-targets -- -D warnings
	cargo clippy --lib --features hydrate --target wasm32-unknown-unknown -- -D warnings

test: ## Run the behaviour tests
	cargo test --features ssr

check: fmt-check lint test ## Format, lint and test, as the ci gate does

clean: ## Remove build output
	cargo clean
