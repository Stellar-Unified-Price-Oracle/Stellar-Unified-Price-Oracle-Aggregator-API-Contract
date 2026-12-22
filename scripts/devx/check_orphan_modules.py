#!/usr/bin/env python3
"""Fail when a `.rs` file under a crate's `src/` is not declared as a module (#959).

A file counts as declared when some `.rs` file in the same crate's `src/`
references it, either as `mod foo;` / `pub mod foo;` (for `foo.rs` or
`foo/mod.rs`) or via `#[path = "..."]`. Files reachable only through a
`#[path]` attribute are followed transitively.

Usage:
  check_orphan_modules.py            report orphan modules and exit 1 if any
  check_orphan_modules.py --check    same (CI entry point)
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]

MOD_RE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;", re.M)
PATH_ATTR_RE = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')


def crate_src_dirs():
    """Every `src/` directory belonging to a crate in the workspace."""
    dirs = []
    for cargo in sorted(ROOT.rglob("Cargo.toml")):
        if "target" in cargo.parts or "node_modules" in cargo.parts:
            continue
        src = cargo.parent / "src"
        if src.is_dir():
            dirs.append(src)
    return dirs


def declared_paths(src: pathlib.Path):
    """Return the set of `.rs` files reachable from the crate roots."""
    roots = [p for p in (src / "lib.rs", src / "main.rs") if p.exists()]
    seen = set()
    stack = list(roots)
    while stack:
        current = stack.pop()
        if current in seen or not current.exists():
            continue
        seen.add(current)
        text = current.read_text(errors="replace")
        base = current.parent
        for name in MOD_RE.findall(text):
            for cand in (base / f"{name}.rs", base / name / "mod.rs"):
                if cand.exists():
                    stack.append(cand)
        for rel in PATH_ATTR_RE.findall(text):
            cand = (base / rel).resolve()
            if cand.exists():
                stack.append(cand)
    return seen


def orphans(src: pathlib.Path):
    declared = declared_paths(src)
    return sorted(
        p for p in src.rglob("*.rs") if p.resolve() not in {d.resolve() for d in declared}
    )


def main() -> int:
    failures = []
    for src in crate_src_dirs():
        for orphan in orphans(src):
            failures.append(str(orphan.relative_to(ROOT)))
    if failures:
        print("Orphan .rs files not declared as modules:", file=sys.stderr)
        for f in failures:
            print(f"  {f}", file=sys.stderr)
        return 1
    print("No orphan modules found.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
