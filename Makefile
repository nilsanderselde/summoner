# Summoner DAW Makefile

.PHONY: help gui run build release build-gui build-gui-release build-gui-windows build-gui-linux build-gui-macos test check clippy verify fmt fmt-fix presets clean clean-temp clean-temp-dry

# Default target
.DEFAULT_GOAL := help

## help: Display available make targets
help:
	@echo "Summoner DAW - Available Make Targets:"
	@echo ""
	@echo "  Run:"
	@echo "    make gui                  - Run Summoner with GUI (optional: PROJECT=path/to.toml)"
	@echo "    make run                  - Run Summoner CLI (cargo run -p summon)"
	@echo ""
	@echo "  Build:"
	@echo "    make build                - Build debug workspace"
	@echo "    make release              - Build release workspace"
	@echo "    make build-gui            - Build debug workspace with GUI enabled"
	@echo "    make build-gui-release    - Build release workspace with GUI enabled"
	@echo "    make build-gui-windows    - Build GUI release for Windows (x86_64-pc-windows-msvc)"
	@echo "    make build-gui-linux      - Build GUI release for Linux (x86_64-unknown-linux-gnu)"
	@echo "    make build-gui-macos      - Build GUI release for macOS (x86_64-apple-darwin)"
	@echo ""
	@echo "  Quality & Verification:"
	@echo "    make verify               - Definition of done (fmt, clippy, tests, capabilities)"
	@echo "    make test                 - Run all workspace tests with GUI enabled"
	@echo "    make check                - Check workspace compilation without producing binaries"
	@echo "    make clippy               - Run clippy with GUI enabled (-D warnings)"
	@echo "    make fmt                  - Check code formatting"
	@echo "    make fmt-fix              - Auto-format code with rustfmt"
	@echo ""
	@echo "  Assets & Cleanup:"
	@echo "    make presets              - Generate drum presets (python generate_drum_presets.py)"
	@echo "    make clean                - Clean cargo build target directory"
	@echo "    make clean-temp-dry       - Preview reclaimable temp/staging/debug disk usage"
	@echo "    make clean-temp           - Safely prune packs_staging, stale temp, and oversized debug artifacts"

## gui: Run Summoner with GUI (optionally pass PROJECT=path/to/session.toml)
gui:
	cargo run -p summon --features gui -- gui $(PROJECT)

## run: Run the main Summoner DAW CLI binary
run:
	cargo run -p summon

## build: Build the workspace in debug mode
build:
	cargo build --workspace

## release: Build the workspace in release mode
release:
	cargo build --workspace --release

## build-gui: Build workspace with GUI feature enabled
build-gui:
	cargo build --workspace --features summon/gui

## build-gui-release: Build release workspace with GUI feature enabled
build-gui-release:
	cargo build --workspace --features summon/gui --release

## build-gui-windows: Cross-compile/Build GUI release binary for Windows
build-gui-windows:
	cargo build --workspace --features summon/gui --release --target x86_64-pc-windows-msvc

## build-gui-linux: Cross-compile/Build GUI release binary for Linux (Debian/Arch)
build-gui-linux:
	cargo build --workspace --features summon/gui --release --target x86_64-unknown-linux-gnu

## build-gui-macos: Cross-compile/Build GUI release binary for macOS
build-gui-macos:
	cargo build --workspace --features summon/gui --release --target x86_64-apple-darwin

## test: Run all tests in the workspace with GUI enabled
test:
	cargo test --workspace --features summon/gui

## check: Check compilation without producing binaries
check:
	cargo check --workspace

## clippy: Run clippy exactly as CI does (warnings are errors, GUI enabled)
clippy:
	cargo clippy --workspace --all-targets --features summon/gui -- -D warnings

## verify: THE definition of done. Mirrors CI; must exit 0 before any commit.
verify: fmt clippy
	cargo test --workspace --all-targets --features summon/gui
	cargo run -p summon -- capabilities --deny-simulated

## fmt: Check code formatting
fmt:
	cargo fmt --all -- --check

## fmt-fix: Auto-format code with rustfmt
fmt-fix:
	cargo fmt --all

## presets: Execute generate_drum_presets.py script
presets:
	python generate_drum_presets.py

## clean: Remove cargo build target directory
clean:
	cargo clean

## clean-temp-dry: Preview reclaimable temp/staging/debug disk usage without deleting
clean-temp-dry:
	python scripts/cleanup_temp.py --dry-run

## clean-temp: Safely prune packs_staging, stale %TEMP%, and oversized target/debug (never interferes with active runs)
clean-temp:
	python scripts/cleanup_temp.py
