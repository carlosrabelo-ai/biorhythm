MAKEFLAGS += --no-print-directory

.DEFAULT_GOAL := help

.PHONY: build check clean deb fmt help install lint package quality run setup test uninstall

help: ## Show available targets
	@$(MAKE) -C biorhythm help

setup: ## Fetch crate dependencies
	@$(MAKE) -C biorhythm setup

build: ## Release-build into target/release/
	@$(MAKE) -C biorhythm build

run: ## Run binary
	@$(MAKE) -C biorhythm run ARGS="$(ARGS)"

test: ## Run cargo test
	@$(MAKE) -C biorhythm test

check: ## Type-check with cargo check
	@$(MAKE) -C biorhythm check

lint: ## Run clippy
	@$(MAKE) -C biorhythm lint

fmt: ## Format with rustfmt
	@$(MAKE) -C biorhythm fmt

quality: ## fmt + clippy + test
	@$(MAKE) -C biorhythm quality

install: ## Install to ~/.local/bin (requires prior make build)
	@$(MAKE) -C biorhythm install

uninstall: ## Remove from ~/.local/bin (sudo only if needed)
	@$(MAKE) -C biorhythm uninstall

package: ## Build a .deb into dist/ (requires prior make build)
	@$(MAKE) -C biorhythm package

deb: package ## Alias for package

clean: ## Remove target/ and dist/
	@$(MAKE) -C biorhythm clean
