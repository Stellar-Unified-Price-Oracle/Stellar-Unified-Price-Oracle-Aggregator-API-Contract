#!/usr/bin/env python3
"""Single version source of truth check (issue #835).

`interface/package.json` is the canonical version. Every other place that
declares the released version must agree with it:

  - interface/versions.json  (must have an entry for the version)
  - contracts/price-oracle/Cargo.toml
  - contracts/minimal-oracle/Cargo.toml
  - package.json (root, when it declares a version)
  - any SDK package.json under sdk/ or packages/ (when present)

It also validates the workspace compatibility metadata (issue #1047):
`[workspace.metadata.compatibility]` in the root Cargo.toml must agree with
the `soroban-sdk` version locked in Cargo.lock, and every target's
(protocol, sdk) pair must appear in `supported`.

Usage:
  check_versions.py            print the canonical version and exit 0
  check_versions.py --check    CI: fail on any mismatch
"""
import json, re, sys, pathlib
try:
    import tomllib
except ModuleNotFoundError:  # Python < 3.11
    tomllib = None

ROOT = pathlib.Path(__file__).resolve().parents[2]
CANONICAL = ROOT / "interface/package.json"
VERSIONS = ROOT / "interface/versions.json"
CRATES = [
    ROOT / "contracts/price-oracle/Cargo.toml",
    ROOT / "contracts/minimal-oracle/Cargo.toml",
]
SDK_DIRS = [ROOT / "sdk", ROOT / "packages"]
ROOT_CARGO = ROOT / "Cargo.toml"
CARGO_LOCK = ROOT / "Cargo.lock"
SDK_CRATE = "soroban-sdk"


def canonical_version():
    return json.loads(CANONICAL.read_text())["version"]


def crate_version(path):
    m = re.search(r'^version\s*=\s*"([^"]+)"', path.read_text(), re.M)
    return m[1] if m else None


def sdk_packages():
    out = []
    for d in SDK_DIRS:
        if d.is_dir():
            out.extend(sorted(d.glob("*/package.json")))
    return out


def collect():
    """Return [(label, version)] for every declared version."""
    found = [("interface/package.json", canonical_version())]
    root_pkg = ROOT / "package.json"
    if root_pkg.exists():
        v = json.loads(root_pkg.read_text()).get("version")
        if v:
            found.append(("package.json", v))
    for c in CRATES:
        if c.exists():
            found.append((str(c.relative_to(ROOT)), crate_version(c)))
    for p in sdk_packages():
        found.append((str(p.relative_to(ROOT)), json.loads(p.read_text()).get("version")))
    return found


def _load_toml(path):
    if tomllib is None:
        raise RuntimeError("tomllib is required (Python 3.11+)")
    with path.open("rb") as fh:
        return tomllib.load(fh)


def locked_sdk_version():
    """Return the version of soroban-sdk locked in Cargo.lock, or None."""
    if not CARGO_LOCK.exists():
        return None
    lock = _load_toml(CARGO_LOCK)
    versions = {
        pkg.get("version")
        for pkg in lock.get("package", [])
        if pkg.get("name") == SDK_CRATE
    }
    versions.discard(None)
    if not versions:
        return None
    if len(versions) > 1:
        return sorted(versions)
    return next(iter(versions))


def compatibility_metadata():
    """Return the [workspace.metadata.compatibility] table, or None."""
    if not ROOT_CARGO.exists():
        return None
    cargo = _load_toml(ROOT_CARGO)
    return (
        cargo.get("workspace", {})
        .get("metadata", {})
        .get("compatibility")
    )


def check_compatibility():
    """Validate compatibility metadata against Cargo.lock (issue #1047)."""
    errs = []
    meta = compatibility_metadata()
    if meta is None:
        return ["Cargo.toml is missing [workspace.metadata.compatibility]"]
    locked = locked_sdk_version()
    if locked is None:
        errs.append(f"Cargo.lock has no locked {SDK_CRATE} package")
    elif isinstance(locked, list):
        errs.append(
            f"Cargo.lock locks multiple {SDK_CRATE} versions: {', '.join(locked)}"
        )
    supported = meta.get("supported") or []
    targets = meta.get("targets") or []
    if not supported:
        errs.append("[workspace.metadata.compatibility] has no `supported` entries")
    for entry in supported:
        sdk = entry.get("sdk")
        if isinstance(locked, str) and sdk != locked:
            errs.append(
                f"compatibility supported entry declares sdk {sdk!r}, "
                f"but Cargo.lock locks {SDK_CRATE} {locked!r}"
            )
    for target in targets:
        pair = (target.get("protocol"), target.get("sdk"))
        if not any(
            (e.get("protocol"), e.get("sdk")) == pair for e in supported
        ):
            errs.append(
                f"compatibility target {pair!r} is not listed in `supported`"
            )
    return errs


def main():
    want = canonical_version()
    if "--check" not in sys.argv:
        print(want)
        return
    errs = []
    for label, got in collect():
        if got != want:
            errs.append(f"{label} declares {got!r}, expected {want!r} (from interface/package.json)")
    versions = json.loads(VERSIONS.read_text())
    if want not in versions:
        errs.append(f"interface/versions.json has no entry for {want}")
    errs.extend(check_compatibility())
    if errs:
        print("\n".join(errs), file=sys.stderr)
        sys.exit(1)
    print(f"version {want} consistent")


if __name__ == "__main__":
    main()
