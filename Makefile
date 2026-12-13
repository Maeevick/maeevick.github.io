include tools.mk

SHELL := bash
.SHELLFLAGS := -euo pipefail -c

AUDITED_WORKFLOWS := $(wildcard .github/workflows/*.yml .github/workflows/*.yaml)

.DEFAULT_GOAL := help
.PHONY: help secrets workflows

help: ## List the targets
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*## "} {printf "  %-10s %s\n", $$1, $$2}'

secrets: $(TOOLS_BIN)/gitleaks ## Fail on any secret in the whole git history
	gitleaks git --no-banner --redact --exit-code 1 .

workflows: $(TOOLS_BIN)/actionlint $(TOOLS_BIN)/zizmor ## Lint the audited workflows and audit their security
	actionlint $(AUDITED_WORKFLOWS)
	zizmor --offline --min-severity low $(AUDITED_WORKFLOWS) .github/dependabot.yml
