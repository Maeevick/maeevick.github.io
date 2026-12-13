# CI tools for linux x86_64, pinned by version and SHA-256, verified before use.
# Checksums: GitHub release asset digests, cross-checked with each project's published
# checksum file on 2026-12-13, except where a line says otherwise.
# Adopted releases are at least 7 days old (cooldown), so the ecosystem can catch a bad one.

TOOLS := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))/.tools
TOOLS_BIN := $(TOOLS)/bin
export PATH := $(TOOLS_BIN):$(PATH)

ACTIONLINT_VERSION := 1.7.12
ACTIONLINT_SHA256 := 8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8
ACTIONLINT_URL := https://github.com/rhysd/actionlint/releases/download/v$(ACTIONLINT_VERSION)/actionlint_$(ACTIONLINT_VERSION)_linux_amd64.tar.gz

# zizmor publishes no checksum file: GitHub release asset digest only.
ZIZMOR_VERSION := 1.33.1
ZIZMOR_SHA256 := 3e6a301c7a820a2501915f5a9de8c0486da82bdec7965f068477538a98743d43
ZIZMOR_URL := https://github.com/zizmorcore/zizmor/releases/download/v$(ZIZMOR_VERSION)/zizmor-x86_64-unknown-linux-gnu.tar.gz

GITLEAKS_VERSION := 8.30.1
GITLEAKS_SHA256 := 551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb
GITLEAKS_URL := https://github.com/gitleaks/gitleaks/releases/download/v$(GITLEAKS_VERSION)/gitleaks_$(GITLEAKS_VERSION)_linux_x64.tar.gz

CARGO_DENY_VERSION := 0.22.3
CARGO_DENY_SHA256 := f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c
CARGO_DENY_URL := https://github.com/EmbarkStudios/cargo-deny/releases/download/$(CARGO_DENY_VERSION)/cargo-deny-$(CARGO_DENY_VERSION)-x86_64-unknown-linux-musl.tar.gz

TAILWIND_VERSION := 4.3.5
TAILWIND_SHA256 := e47695cee3f0d90623a91f3939b08bdee610eb5ad99340adff9d4145b284d6cc
TAILWIND_URL := https://github.com/tailwindlabs/tailwindcss/releases/download/v$(TAILWIND_VERSION)/tailwindcss-linux-x64

# Must match the wasm-bindgen version in site/Cargo.lock.
WASM_BINDGEN_VERSION := 0.2.121
WASM_BINDGEN_SHA256 := 3039f38f65fe237b640cf06a140c919ca8d717ec5012146d145d3f27bb4d6b28
WASM_BINDGEN_URL := https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$(WASM_BINDGEN_VERSION)/wasm-bindgen-$(WASM_BINDGEN_VERSION)-x86_64-unknown-linux-musl.tar.gz

# The version cargo-leptos 0.3.13 targets. Checksum: the project's .sha256 file (no API digest for this release).
BINARYEN_VERSION := 123
BINARYEN_SHA256 := e959f2170af4c20c552e9de3a0253704d6a9d2766e8fdb88e4d6ac4bae9388fe
BINARYEN_URL := https://github.com/WebAssembly/binaryen/releases/download/version_$(BINARYEN_VERSION)/binaryen-version_$(BINARYEN_VERSION)-x86_64-linux.tar.gz

LYCHEE_VERSION := 0.24.2
LYCHEE_SHA256 := 1f4e0ef7f6554a6ed33dd7ac144fb2e1bbed98598e7af973042fc5cd43951c9a
LYCHEE_URL := https://github.com/lycheeverse/lychee/releases/download/lychee-v$(LYCHEE_VERSION)/lychee-x86_64-unknown-linux-gnu.tar.gz

SYFT_VERSION := 1.57.2
SYFT_SHA256 := ad92bd3ec1b94a3df01d4d0aec199afa9c42b72e86da436ff5f837914d32706b
SYFT_URL := https://github.com/anchore/syft/releases/download/v$(SYFT_VERSION)/syft_$(SYFT_VERSION)_linux_amd64.tar.gz

# Crates.io only (no GitHub release): cargo checks the crate against the index checksum.
# no_downloads makes a missing tool fail the build instead of fetching it unverified.
CARGO_LEPTOS_VERSION := 0.3.13

# $(call install-archived,name,url,sha256): download, verify, unpack, install the named binary
define install-archived
	@mkdir -p $(TOOLS)/downloads/$(1) $(TOOLS_BIN)
	curl -fsSL --proto '=https' --tlsv1.2 -o $(TOOLS)/downloads/$(1).tar.gz $(2)
	echo "$(3)  $(TOOLS)/downloads/$(1).tar.gz" | sha256sum --check --strict -
	tar -xzf $(TOOLS)/downloads/$(1).tar.gz -C $(TOOLS)/downloads/$(1)
	install -m 0755 "$$(find $(TOOLS)/downloads/$(1) -type f -name $(1) -perm -u+x | head -n 1)" $(TOOLS_BIN)/$(1)
endef

$(TOOLS_BIN)/actionlint:
	$(call install-archived,actionlint,$(ACTIONLINT_URL),$(ACTIONLINT_SHA256))

$(TOOLS_BIN)/zizmor:
	$(call install-archived,zizmor,$(ZIZMOR_URL),$(ZIZMOR_SHA256))

$(TOOLS_BIN)/gitleaks:
	$(call install-archived,gitleaks,$(GITLEAKS_URL),$(GITLEAKS_SHA256))

$(TOOLS_BIN)/cargo-deny:
	$(call install-archived,cargo-deny,$(CARGO_DENY_URL),$(CARGO_DENY_SHA256))

$(TOOLS_BIN)/wasm-bindgen:
	$(call install-archived,wasm-bindgen,$(WASM_BINDGEN_URL),$(WASM_BINDGEN_SHA256))

$(TOOLS_BIN)/wasm-opt:
	$(call install-archived,wasm-opt,$(BINARYEN_URL),$(BINARYEN_SHA256))

$(TOOLS_BIN)/lychee:
	$(call install-archived,lychee,$(LYCHEE_URL),$(LYCHEE_SHA256))

$(TOOLS_BIN)/syft:
	$(call install-archived,syft,$(SYFT_URL),$(SYFT_SHA256))

$(TOOLS_BIN)/tailwindcss:
	@mkdir -p $(TOOLS)/downloads $(TOOLS_BIN)
	curl -fsSL --proto '=https' --tlsv1.2 -o $(TOOLS)/downloads/tailwindcss $(TAILWIND_URL)
	echo "$(TAILWIND_SHA256)  $(TOOLS)/downloads/tailwindcss" | sha256sum --check --strict -
	install -m 0755 $(TOOLS)/downloads/tailwindcss $(TOOLS_BIN)/tailwindcss

$(TOOLS_BIN)/cargo-leptos:
	cargo install cargo-leptos --version $(CARGO_LEPTOS_VERSION) --locked --features no_downloads --root $(TOOLS)
