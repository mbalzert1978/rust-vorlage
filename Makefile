# Befehle für Menschen und Agenten. Übersicht: `make` oder `make help`.
# Nie zwei Builds gleichzeitig (WSL hat 7 GB, `.cargo/config.toml`).

CARGO ?= cargo

.DEFAULT_GOAL := help
.PHONY: help hooks build release check test clippy fmt fmt-check

help: ## Diese Übersicht
	@awk 'BEGIN {FS = ":.*## "} /^[a-z-]+:.*## / {printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2} \
		/^## / {printf "\n%s\n", substr($$0, 4)}' $(MAKEFILE_LIST)

## Einrichtung

hooks: ## Schaltet den Pre-commit-Hook aus .githooks ein (einmal je Klon)
	git config core.hooksPath .githooks

## Bauen

build: ## Debug-Build
	$(CARGO) build --workspace

release: ## Release-Build
	$(CARGO) build --workspace --release

## Prüfen (vor jedem Commit `make check`)

check: fmt-check clippy test ## Alles vor einem Commit
	@echo "check grün"

test: ## Tests aller Crates
	$(CARGO) test --workspace

clippy: ## Clippy, Warnungen sind Fehler
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Formatieren
	$(CARGO) fmt --all

fmt-check: ## Format prüfen, nichts ändern
	$(CARGO) fmt --all --check
