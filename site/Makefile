include ../tools.mk

SHELL := bash
.SHELLFLAGS := -euo pipefail -c

SITE_ROOT := target/site
DIST := target/dist
ADDRESS ?= 127.0.0.1:8080
SITE := ./target/release/site
PAGES := / /fr/ /ai-in-production-safely/ /fr/ai-in-production-safely/ /vault/founder-checklist/
GONE_PAGES := /trix-lab/hello-trix/ /grimble-codex/grimble-archivist/
LIGHTHOUSE_MIN_SCORE := 0.95
LIVE_URL ?= https://www.maeevick.com

export LEPTOS_TAILWIND_VERSION := v$(TAILWIND_VERSION)

.DEFAULT_GOAL := help
.PHONY: help dev build dist serve preview fmt fmt-check lint test lockfile check \
	ci-rust ci-tools ci-node audit html links sbom smoke smoke-live lighthouse lighthouse-live lighthouse-at clean

help: ## List the targets
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "} {printf "  %-11s %s\n", $$1, $$2}'

# --- edit, build, serve ------------------------------------------------------

dev: ## Edit with live reload (renders on request, not the deployed files)
	cargo leptos watch

build: ## Build the server binary, the islands' wasm and the css, optimised
	cargo leptos build --release

dist: build ## Generate and finalize the static site, published in target/dist
	$(SITE) generate
	rm -rf $(DIST)
	cp -R $(SITE_ROOT) $(DIST)
	rm -f $(DIST)/pkg/*.d.ts
	find $(DIST) -name .DS_Store -delete

serve: ## Serve target/dist like github pages, at ADDRESS
	$(SITE) serve $(DIST) $(ADDRESS)

preview: dist serve ## Build the static site, then serve it

# --- the gate on the code ----------------------------------------------------

fmt: ## Format the code
	cargo fmt

fmt-check: ## Fail on unformatted code
	cargo fmt --check

lint: ## Fail on any clippy warning, server and browser sides
	cargo clippy --locked --features ssr --all-targets -- -D warnings
	cargo clippy --locked --lib --features hydrate --target wasm32-unknown-unknown -- -D warnings

test: ## Run the behaviour tests
	cargo test --locked --features ssr

lockfile: ## Fail when Cargo.lock no longer matches Cargo.toml
	cargo metadata --locked --format-version 1 > /dev/null

check: fmt-check lockfile lint test ## Format, lockfile, lint and test, as the ci gate does

# --- ci: pinned tools (linux x86_64), audits and checks on the built site -----

ci-rust: ## Install the rust toolchain pinned in rust-toolchain.toml
	rustup toolchain install

ci-tools: $(TOOLS_BIN)/cargo-leptos $(TOOLS_BIN)/tailwindcss $(TOOLS_BIN)/wasm-bindgen $(TOOLS_BIN)/wasm-opt ## Install the verified build tools

ci-node: ## Install the browser-side checkers from the lockfile, scripts off
	cd ci && npm ci --ignore-scripts && npm audit signatures

audit: $(TOOLS_BIN)/cargo-deny ## Fail on advisories, licences, bans and sources (rust), high advisories (npm)
	cargo deny --locked check
	cd ci && npm audit --audit-level=high

html: ## Fail on invalid html in the built site (needs ci-node)
	ci/node_modules/.bin/html-validate --config ci/.htmlvalidate.json '$(DIST)/**/*.html'

links: $(TOOLS_BIN)/lychee ## Fail on a broken internal link in the built site
	lychee --offline --no-progress --root-dir "$(abspath $(DIST))" '$(DIST)/**/*.html'

sbom: $(TOOLS_BIN)/syft ## Write the CycloneDX SBOM of the rust and npm dependencies
	syft scan dir:. --source-name maeevick-site --exclude './target/**' --exclude './ci/node_modules/**' \
		-o cyclonedx-json=target/sbom.cdx.json

smoke: ## Serve the built site and check its pages, their social cards, its 404 and its absence of scripts
	$(SITE) serve $(DIST) $(ADDRESS) & server=$$!; trap 'kill $$server' EXIT; \
	curl -fsS -o /dev/null --retry 10 --retry-delay 1 --retry-connrefused "http://$(ADDRESS)/"; \
	for page in $(PAGES); do \
		body="$$(curl -fsS "http://$(ADDRESS)$$page")"; \
		if grep -q '<script' <<< "$$body"; then echo "script found on $$page"; exit 1; fi; \
		grep -q 'property="og:image" content="$(LIVE_URL)/img/og-image.png"' <<< "$$body" || { echo "no og:image on $$page"; exit 1; }; \
		grep -q 'name="twitter:image" content="$(LIVE_URL)/img/twitter-card.png"' <<< "$$body" || { echo "no twitter:image on $$page"; exit 1; }; \
		echo "ok 200, no script, social cards: $$page"; \
	done; \
	for page in $(GONE_PAGES); do \
		status="$$(curl -sS -o /dev/null -w '%{http_code}' "http://$(ADDRESS)$$page")"; \
		[[ "$$status" == 404 ]] || { echo "expected 404 on $$page, got $$status"; exit 1; }; \
		echo "ok 404: $$page"; \
	done

smoke-live: ## Check the deployed site at LIVE_URL: its pages answer 200, an old page 404
	for page in $(PAGES); do \
		curl -fsS -o /dev/null --retry 5 --retry-delay 10 "$(LIVE_URL)$$page"; echo "ok 200: $(LIVE_URL)$$page"; \
	done; \
	status="$$(curl -sS -o /dev/null -w '%{http_code}' "$(LIVE_URL)$(firstword $(GONE_PAGES))")"; \
	[[ "$$status" == 404 ]] || { echo "expected 404, got $$status"; exit 1; }; echo "ok 404: $(firstword $(GONE_PAGES))"

lighthouse: ## Serve target/dist and audit it with lighthouse (needs ci-node, chrome and jq)
	$(SITE) serve $(DIST) $(ADDRESS) & server=$$!; trap 'kill $$server' EXIT; \
	curl -fsS -o /dev/null --retry 10 --retry-delay 1 --retry-connrefused "http://$(ADDRESS)/"; \
	$(MAKE) --no-print-directory lighthouse-at BASE_URL="http://$(ADDRESS)"

lighthouse-live: ## Audit the deployed site at LIVE_URL with lighthouse (needs ci-node, chrome and jq)
	$(MAKE) --no-print-directory lighthouse-at BASE_URL="$(LIVE_URL)"

lighthouse-at: ## Fail when a page at BASE_URL scores under LIGHTHOUSE_MIN_SCORE, mobile or desktop
	mkdir -p target/lighthouse; \
	for page in $(PAGES); do for preset in mobile desktop; do \
		report="target/lighthouse/$$(tr '/' '_' <<< "$$page")-$$preset.json"; \
		flags=(--quiet --output=json --output-path="$$report" --only-categories=performance,accessibility,best-practices,seo --chrome-flags="--headless=new --no-sandbox"); \
		[[ "$$preset" == desktop ]] && flags+=(--preset=desktop); \
		ci/node_modules/.bin/lighthouse "$(BASE_URL)$$page" "$${flags[@]}"; \
		echo "$$page $$preset $$(jq -r '[.categories[] | "\(.id)=\(.score)"] | join(" ")' "$$report")"; \
		jq -e --argjson min $(LIGHTHOUSE_MIN_SCORE) 'all(.categories[]; .score >= $$min)' "$$report" > /dev/null; \
	done; done

clean: ## Remove build output
	cargo clean
