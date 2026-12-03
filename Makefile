SHELL := /bin/sh
.DEFAULT_GOAL := help
# Packaging and verification share Cargo's local build directory.
.NOTPARALLEL:

CARGO ?= cargo
RUSTC ?= rustc
PYTHON ?= python3
URL ?= https://work.example/
CARGO_TARGET_DIR ?= $(CURDIR)/target
TARGET ?= $(shell $(RUSTC) -vV | awk '/^host: / {print $$2}')
ARCH = $(if $(filter aarch64-apple-darwin,$(TARGET)),arm64,$(if $(filter x86_64-apple-darwin,$(TARGET)),x86_64))
OUTPUT := output
APP = $(OUTPUT)/$(ARCH)/Link Router.app
ARCHIVE = $(OUTPUT)/Link-Router-macos-$(ARCH).zip
export CARGO CARGO_TARGET_DIR

.PHONY: help doctor setup worktree-setup dev stop fmt check test verify build clean \
	package package-check format-check lint scripts-check test-rust test-hooks \
	skills-verify skills-docs-check workflow-lint audit require-macos-target

##@ Базовые команды
help: ## Показать команды проекта
	@printf 'Link Router\n'
	@awk 'BEGIN {FS = ":.*## "} /^##@/ {printf "\n%s\n", substr($$0, 5)} /^[a-zA-Z0-9_-]+:.*## / {printf "  %-16s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

doctor: ## Проверить Rust, зависимости команд и подключение Git-хуков; только чтение
	$(PYTHON) scripts/checkout.py doctor

setup: ## Подготовить Rust и зависимости по lockfile, проверить скиллы и подключить Git-хуки
	$(PYTHON) scripts/checkout.py setup

worktree-setup: ## Подготовить уже созданный worktree без копирования личного TOML
	$(PYTHON) scripts/checkout.py worktree-setup

dev: ## Проверить URL из URL=... на демонстрационном конфиге в foreground
	$(CARGO) run --locked -- --config config.example.toml check "$(URL)"

stop: ## Показать, как остановить foreground-команду разработки
	@printf 'У make dev нет фонового процесса. Для остановки foreground-команды используй Ctrl+C.\n' >&2; exit 2

fmt: ## Применить форматирование Rust
	$(CARGO) fmt

check: format-check lint scripts-check ## Проверить Rust, shell-скрипты и конфигурацию пакета

test: test-rust test-hooks ## Запустить Rust-тесты и Git-фикстуры один раз

verify: check test ## Выполнить check, затем test

clean: ## Удалить target и текущие сборки, сохранить output/archive и пользовательский конфиг
	$(PYTHON) scripts/checkout.py clean

##@ Сборка для macOS
build: require-macos-target ## Собрать подписанный локально .app в output/
	LINK_ROUTER_BUILD_TARGET="$(TARGET)" ./build-app.sh --replace "$(APP)"

package: build ## Собрать ZIP для выбранной архитектуры в output/
	@set -eu; \
	test ! -d "$(ARCHIVE)" && test ! -L "$(ARCHIVE)" || { \
		printf 'Нельзя заменить архив по пути %s.\n' "$(ARCHIVE)" >&2; exit 1; \
	}; \
	staging=$$(mktemp -d "$(OUTPUT)/.package.XXXXXX"); \
	trap 'rm -f "$$staging/archive.zip"; rmdir "$$staging"' EXIT; \
	/usr/bin/ditto --noextattr --norsrc -c -k --keepParent "$(APP)" "$$staging/archive.zip"; \
	/bin/mv -f "$$staging/archive.zip" "$(ARCHIVE)"; \
	printf '%s\n' "$(ARCHIVE)"

package-check: require-macos-target ## Проверить готовый ZIP, подпись, архитектуру и маршрут CLI
	$(PYTHON) scripts/checks/package.py "$(ARCHIVE)" "$(ARCH)"

##@ Отдельные проверки
format-check: ## Проверить форматирование без записи
	$(CARGO) fmt --check

lint: ## Выполнить Clippy с ошибкой на предупреждениях
	$(CARGO) clippy --locked --all-targets -- -D warnings

scripts-check: ## Проверить синтаксис shell и метаданные macOS
	@for script in build-app.sh .githooks/pre-commit .githooks/commit-msg .githooks/pre-push .agents/scripts/skillsx; do sh -n "$$script" || exit; done
	$(PYTHON) -c 'import plistlib, tomllib; p=plistlib.load(open("Info.plist", "rb")); c=tomllib.load(open("Cargo.toml", "rb")); assert p["CFBundleShortVersionString"] == c["package"]["version"]'

test-rust: ## Проверить обнаружение обязательных Rust-тестов и запустить набор
	$(PYTHON) scripts/checks/rust-tests.py

test-hooks: ## Проверить Git-хуки во временных репозиториях
	$(PYTHON) scripts/checks/test-hooks.py

skills-verify: ## Сверить хеши установленных агентских скиллов через SkillsX
	.agents/scripts/skillsx verify

skills-docs-check: ## Проверить пути и якоря, которые требуют установленные скиллы
	$(PYTHON) scripts/checks/skills-docs.py

workflow-lint: ## Проверить GitHub Actions с установленным actionlint
	actionlint

audit: ## Проверить RustSec, лицензии и источники зависимостей; может читать сеть
	$(CARGO) deny check

require-macos-target:
	@test "$$(uname -s)" = Darwin && test -n "$(ARCH)" || { \
		printf 'Сборка требует macOS и TARGET=aarch64-apple-darwin или TARGET=x86_64-apple-darwin.\n' >&2; exit 2; \
	}
