MAKEFLAGS += --no-print-directory

.DEFAULT_GOAL := help

.PHONY: build check clean deb fmt help install lint package quality run setup test uninstall

help: ## Show available targets
	@echo "biorhythm - Available targets"
	@echo ""
	@grep -hE '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) \
		| sort \
		| awk 'BEGIN {FS = ":.*## "} {printf "  %-15s %s\n", $$1, $$2}'

setup: ## Fetch crate dependencies
	@../.make/setup.sh

build: ## Release-build into target/release/
	@../.make/build.sh

run: ## Run binary
	@../.make/run.sh $(ARGS)

test: ## Run cargo test
	@../.make/test.sh

install: ## Install to ~/.local/bin (requires prior make build)
	@../.make/install.sh

uninstall: ## Remove from ~/.local/bin (sudo only if needed)
	@../.make/uninstall.sh

package: ## Build a .deb into dist/ (requires prior make build)
	@../.make/package.sh

deb: package ## Alias for package

check: ## Type-check with cargo check
	@../.make/check.sh

lint: ## Run clippy
	@../.make/lint.sh

fmt: ## Format with rustfmt
	@../.make/fmt.sh

quality: ## fmt + clippy + test
	@../.make/quality.sh

clean: ## Remove target/ and dist/
	@../.make/clean.sh
