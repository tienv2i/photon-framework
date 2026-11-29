# Photon Framework (Pure L1 Deep Framework + L2 Shared Components)

_default:
    @just --list

# Run all L1/L2 architectural dependency gates, formatting, clippy, and unit/integration tests
check:
    python3 scripts/check_deps.py
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo test -p fw-ipc --features server

# Check pure L1 deep framework crates only
check-l1:
    python3 scripts/check_deps.py
    cargo test -p fw-protocol -p fw-storage -p fw-runtime -p fw-observe -p fw-shell -p fw-automation -p fw-cli
    cargo test -p fw-ipc --features server

# Check L2 shared component crates only
check-l2:
    python3 scripts/check_deps.py
    cargo test -p comp-image -p comp-dir-scan -p comp-open -p comp-egui-viewport -p comp-egui-kit

# Increment workspace phase version by +1 step (0.1.x-dev -> 0.2.0-dev -> ... -> 0.9.9-dev -> 0.1.0-alpha -> 0.1.0-beta; never 1.0)
bump-phase *args:
    python3 scripts/bump_version.py {{args}}

# Rotate older phase entries out of docs/WALKTHROUGH.md when exceeding threshold
archive-walkthrough:
    python3 scripts/archive_walkthrough.py
