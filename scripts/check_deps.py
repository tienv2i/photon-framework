#!/usr/bin/env python3
"""Automated Cargo dependency graph gate checker for pure L1 + L2 Photon Framework."""

import json
import subprocess
import sys

FORBIDDEN_GUI_CRATES = {
    "egui",
    "eframe",
    "epaint",
    "egui-winit",
    "egui_glow",
    "egui-wgpu",
    "egui_system_font_provider",
    "fontique",
    "rfd",
    "comp-egui-kit",
    "comp-egui-viewport",
    "winit",
    "glow",
    "glutin",
    "glutin-winit",
    "wgpu",
    "iced",
    "iced_core",
    "wayland-client",
    "x11rb",
    "x11-dl",
}

FORBIDDEN_IMAGE_CRATES = {
    "image",
    "png",
    "comp-image",
    "jxl-oxide",
    "resvg",
    "usvg",
    "psd",
}


def cargo_metadata() -> dict:
    out = subprocess.check_output(["cargo", "metadata", "--format-version", "1"], text=True)
    return json.loads(out)


def cargo_tree_packages(pkg: str, edges: str = "normal,build") -> set[str]:
    cmd = [
        "cargo",
        "tree",
        "-p",
        pkg,
        "-e",
        edges,
        "--prefix",
        "none",
        "--format",
        "{p}",
    ]
    out = subprocess.check_output(cmd, text=True)
    names = set()
    for line in out.splitlines():
        line = line.strip()
        if not line:
            continue
        names.add(line.split(" ")[0])
    return names


def main() -> int:
    meta = cargo_metadata()
    ws_ids = set(meta["workspace_members"])
    ws_pkgs = {p["id"]: p for p in meta["packages"] if p["id"] in ws_ids}

    l1_pkgs = sorted(
        p["name"]
        for p in ws_pkgs.values()
        if "/crates/framework/" in p["manifest_path"].replace("\\", "/")
    )
    l2_pkgs = sorted(
        p["name"]
        for p in ws_pkgs.values()
        if "/crates/components/" in p["manifest_path"].replace("\\", "/")
    )
    l3_pkgs = sorted(
        p["name"]
        for p in ws_pkgs.values()
        if "/crates/apps/" in p["manifest_path"].replace("\\", "/")
    )

    errors: list[str] = []

    if l3_pkgs:
        errors.append(
            f"[Boundary] photon-framework must stay pure L1+L2 (found L3 crates: {l3_pkgs})"
        )

    # 1. Every L1 crate (including normal, build, dev) must have ZERO L2, GUI, or image decoder deps
    for pkg in l1_pkgs:
        for edges in ("normal,build", "normal,build,dev"):
            closure = cargo_tree_packages(pkg, edges) - {pkg}
            bad_l2 = closure & set(l2_pkgs)
            bad_gui = closure & FORBIDDEN_GUI_CRATES
            bad_img = closure & FORBIDDEN_IMAGE_CRATES
            if bad_l2:
                errors.append(f"[L1->{edges}] {pkg} depends on L2: {sorted(bad_l2)}")
            if bad_gui:
                errors.append(f"[L1->{edges}] {pkg} depends on GUI crates: {sorted(bad_gui)}")
            if bad_img:
                errors.append(f"[L1->{edges}] {pkg} depends on image decoder: {sorted(bad_img)}")

    # 2. Minimal L1 checks: fw-protocol and fw-storage must not pull tokio, fw-runtime, or fw-ipc
    for minimal_pkg in ("fw-protocol", "fw-storage"):
        if minimal_pkg in l1_pkgs:
            closure = cargo_tree_packages(minimal_pkg, "normal,build") - {minimal_pkg}
            forbidden_runtime = closure & {"tokio", "fw-runtime", "fw-ipc", "tracing-subscriber"}
            if forbidden_runtime:
                errors.append(
                    f"[Minimal L1] {minimal_pkg} pulls runtime/heavy deps: {sorted(forbidden_runtime)}"
                )

    # 3. L2 components must NEVER depend on L1 crates; pure non-GUI L2 crates stay GUI-free
    for pkg in l2_pkgs:
        closure = cargo_tree_packages(pkg, "normal,build,dev") - {pkg}
        bad_l1 = closure & set(l1_pkgs)
        if bad_l1:
            errors.append(f"[L2] {pkg} unexpectedly depends on L1 crates: {sorted(bad_l1)}")
        if pkg in ("comp-image", "comp-dir-scan", "comp-open"):
            bad_gui = closure & FORBIDDEN_GUI_CRATES
            if bad_gui:
                errors.append(f"[L2 pure] {pkg} depends on GUI crates: {sorted(bad_gui)}")
        if pkg in ("comp-dir-scan", "comp-open"):
            bad_img = closure & FORBIDDEN_IMAGE_CRATES
            if bad_img:
                errors.append(f"[L2 pure] {pkg} depends on image crates: {sorted(bad_img)}")

    print("=== Photon Framework Dependency Gate Summary ===")
    print(f"L1 framework crates ({len(l1_pkgs)}): {', '.join(l1_pkgs)}")
    print(f"L2 component crates ({len(l2_pkgs)}): {', '.join(l2_pkgs)}")

    if errors:
        print("\nDEPENDENCY GATE FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print("ALL L1+L2 DEPENDENCY GATES PASSED.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
