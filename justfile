# Photon Framework (Pure L1 Deep Framework + L2 Shared Components)

_default:
    @just --list

# List L1 and L2 crates in this repository
list:
    python3 scripts/fw.py list

# Build all or targeted crates (target: all | l1 | l2 | <crate>)
build target="all" *args:
    python3 scripts/fw.py build {{target}} {{args}}

# Run tests for all or targeted crates (including fw-ipc --features server)
test target="all" *args:
    python3 scripts/fw.py test {{target}} {{args}}

# Fast dev check + targeted tests for a layer or crate
dev target="all":
    python3 scripts/fw.py dev {{target}}

# Scaffold a new standalone 6-crate Automation-First app wired to photon-framework
new-app slug *args:
    python3 scripts/fw.py new-app {{slug}} {{args}}

# Run all L1/L2 architectural dependency gates, formatting, clippy, and unit/integration tests
check:
    python3 scripts/check_deps.py
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo test -p fw-ipc --features server

# Check pure L1 deep framework crates only
check-l1:
    python3 scripts/fw.py check l1

# Check L2 shared component crates only
check-l2:
    python3 scripts/fw.py check l2

# Increment workspace phase version by +1 step (0.1.x-dev -> 0.2.0-dev -> ... -> 0.9.9-dev -> 0.1.0-alpha -> 0.1.0-beta; never 1.0)
bump-phase *args:
    python3 scripts/bump_version.py {{args}}

# Rotate older phase entries out of docs/WALKTHROUGH.md when exceeding threshold
archive-walkthrough *args:
    python3 scripts/archive_walkthrough.py {{args}}
