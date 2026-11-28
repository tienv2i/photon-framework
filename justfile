# Photon Framework — Per-App Build, Install, Install-Dev & Verification Entrypoint

_default:
    @just --list

# List registered applications, selective Cargo packages, binaries, and per-app config paths
apps:
    python3 scripts/app.py list

# Build a single app in debug mode (app: viewer | browser | editor | all)
build app="viewer" *args:
    python3 scripts/app.py build {{app}} {{args}}

# Build a single app in optimized release mode (app: viewer | browser | editor | all)
build-release app="viewer" *args:
    python3 scripts/app.py build {{app}} --release {{args}}

# Build headless + CLI only for an app (0% GUI crates compiled!)
build-headless app="viewer":
    python3 scripts/app.py build {{app}} --release --role headless

# Build lightweight CLI controller only for an app
build-cli app="viewer":
    python3 scripts/app.py build {{app}} --release --role cli

# Build release and install Prod channel for <app> into PREFIX (default: /usr/local)
install app="viewer" *args:
    python3 scripts/app.py install {{app}} {{args}}

# Build release and install Prod channel for <app> into ~/.local (no sudo)
install-user app="viewer" *args:
    python3 scripts/app.py install {{app}} --user {{args}}

# Install side-by-side isolated Dev channel (-dev) for <app> into ~/.local (no sudo, preserves Prod)
install-dev app="viewer" *args:
    python3 scripts/app.py install-dev {{app}} {{args}}

# Uninstall Prod channel for <app> from PREFIX (default: /usr/local)
uninstall app="viewer" *args:
    python3 scripts/app.py uninstall {{app}} {{args}}

# Uninstall Prod channel for <app> from ~/.local
uninstall-user app="viewer" *args:
    python3 scripts/app.py uninstall {{app}} --user {{args}}

# Uninstall side-by-side Dev channel (-dev) for <app> from ~/.local
uninstall-dev app="viewer" *args:
    python3 scripts/app.py uninstall-dev {{app}} {{args}}

# Show resolved per-app config.json and ui_state.json paths for Viewer
config-path profile="prod":
    cargo run -q -p viewer-cli -- --profile {{profile}} --pretty config path

# Run all architectural dependency gates, formatting, clippy, and unit/integration tests
check:
    python3 scripts/check_deps.py
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo test -p fw-ipc --features server
