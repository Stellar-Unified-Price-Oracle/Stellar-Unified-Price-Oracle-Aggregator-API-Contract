#!/usr/bin/env python3
"""Generate an endpoint surface audit table from interface/interface.json."""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INTERFACE_JSON = ROOT / "interface" / "interface.json"
LIB_RS = ROOT / "contracts" / "price-oracle" / "src" / "lib.rs"
AUTH_MATRIX = ROOT / "docs" / "security" / "endpoint-authority-matrix.md"
SRC_DIR = ROOT / "contracts" / "price-oracle" / "src"
OUT_MD = ROOT / "docs" / "endpoint-surface-audit.md"
AUTH_MANIFEST = ROOT / "docs" / "security" / "auth-manifest.json"
HARNESS_RESULTS = ROOT / "target" / "auth-harness-results.json"

# Endpoints that are known to write storage without a `require_auth` path and
# have been reviewed and accepted. Every entry must carry a justification.
# Keep this list sorted; CI fails on any unauthenticated writer not listed here.
ALLOW_LIST: dict[str, str] = {
    # Populated from the reviewed harness run; see docs/security/auth-manifest.json.
}
=======

MODULE_CALL_RE = re.compile(r"(?:crate::)?([a-z_][a-z0-9_]*)::([a-z_][a-z0-9_]*)\s*\(")
ISSUE_RE = re.compile(r"#(\d+)")
PUB_FN_RE = re.compile(r"^(\s*)pub fn ([a-z_][a-z0-9_]*)\s*\(")


def parse_auth_matrix() -> dict[str, str]:
    authority: dict[str, str] = {}
    if not AUTH_MATRIX.exists():
        return authority
    for line in AUTH_MATRIX.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^\|\s*`([a-z_][a-z0-9_]*)`\s*\|\s*`([^`]+)`\s*\|", line)
        if m:
            authority[m.group(1)] = m.group(2)
    return authority


def module_issue_map() -> dict[str, str]:
    issues: dict[str, str] = {}
    for rs in sorted(SRC_DIR.glob("*.rs")):
        if rs.name.endswith("_tests.rs"):
            continue
        head = "\n".join(rs.read_text(encoding="utf-8").splitlines()[:20])
        found = sorted(set(ISSUE_RE.findall(head)), key=int)
        if found:
            issues[rs.stem] = ", ".join(f"#{n}" for n in found[:4])
    return issues


def parse_lib_endpoints() -> dict[str, dict[str, str]]:
    lines = LIB_RS.read_text(encoding="utf-8").splitlines()
    endpoints: dict[str, dict[str, str]] = {}
    mod_issues = module_issue_map()
    i = 0
    while i < len(lines):
        m = PUB_FN_RE.match(lines[i])
        if not m:
            i += 1
            continue
        fn_name = m.group(2)
        doc_lines = []
        j = i - 1
        while j >= 0 and (
            lines[j].lstrip().startswith("///")
            or lines[j].lstrip().startswith("#[")
            or lines[j].strip() == ""
        ):
            if lines[j].lstrip().startswith("///"):
                doc_lines.append(lines[j])
            j -= 1
        doc_text = "\n".join(reversed(doc_lines))

        body_lines = []
        depth = 0
        opened = False
        k = i
        while k < len(lines):
            line = lines[k]
            body_lines.append(line)
            for ch in line:
                if ch == "{":
                    depth += 1
                    opened = True
                elif ch == "}":
                    depth -= 1
            if opened and depth == 0:
                break
            k += 1
        body = "\n".join(body_lines)

        mods = [
            mod
            for mod, _ in MODULE_CALL_RE.findall(body)
            if mod not in {"soroban_sdk", "storage", "events", "types", "errors", "error"}
            and (SRC_DIR / f"{mod}.rs").exists()
        ]
        if not mods:
            mods = [
                mod
                for mod, _ in MODULE_CALL_RE.findall(body)
                if (SRC_DIR / f"{mod}.rs").exists()
            ]
        module = mods[0] if mods else "lib"

        mutates_direct = any(
            tok in body
            for tok in (".set(", ".remove(", ".extend_ttl(", ".update_current_contract_wasm(")
        )
        prefix = fn_name.split("_", 1)[0]
        is_read_name = prefix in {
            "get",
            "is",
            "has",
            "check",
            "verify",
            "list",
            "count",
            "compute",
            "estimate",
            "preview",
            "simulate",
            "explain",
            "export",
            "version",
            "decimals",
            "resolution",
            "description",
            "assets",
            "lastprice",
            "price",
            "prices",
            "twap",
        }

        doc_issues = sorted(set(ISSUE_RE.findall(doc_text + "\n" + body)), key=int)
        if doc_issues:
            orig_issue = ", ".join(f"#{n}" for n in doc_issues[:3])
        elif module in mod_issues:
            orig_issue = mod_issues[module]
        else:
            orig_issue = "—"

        endpoints[fn_name] = {
            "module": module,
            "mutates_direct": "yes" if mutates_direct else ("no" if is_read_name else "yes (delegated)"),
            "body": body,
            "orig_issue": orig_issue,
        }
        i = k + 1
    return endpoints


def build_rows() -> list[tuple[str, str, str, str, str]]:
    iface = json.loads(INTERFACE_JSON.read_text(encoding="utf-8"))
    functions = iface.get("functions", {})
    auth_matrix = parse_auth_matrix()
    lib_info = parse_lib_endpoints()
    rows: list[tuple[str, str, str, str, str]] = []

    for endpoint in functions:
        info = lib_info.get(endpoint, {})
        module = info.get("module", "lib")
        body = info.get("body", "")
        auth = auth_matrix.get(endpoint)
        if auth is None:
            if ".require_auth" in body or "get_admin" in body or "check_role" in body:
                requires_auth = "yes"
            elif info.get("mutates_direct", "yes").startswith("no"):
                requires_auth = "no (public-read)"
            else:
                requires_auth = "delegated / review"
        elif auth == "public-read":
            requires_auth = "no (`public-read`)"
        elif auth == "public":
            requires_auth = "no (`public`)"
        else:
            requires_auth = f"yes (`{auth}`)"

        if auth == "public-read":
            mutates = "no"
        else:
            mutates = info.get("mutates_direct", "unknown")

        orig_issue = info.get("orig_issue", "—")
        rows.append((endpoint, module, mutates, requires_auth, orig_issue))
    return rows


def load_harness_results() -> dict[str, dict[str, object]]:
    """Load per-endpoint harness results if the harness has been run.

    The harness simulates every public endpoint with no auths mocked and
    records whether the call succeeded and whether it wrote storage.
    """
    if not HARNESS_RESULTS.exists():
        return {}
    data = json.loads(HARNESS_RESULTS.read_text(encoding="utf-8"))
    endpoints = data.get("endpoints", data)
    if not isinstance(endpoints, dict):
        return {}
    return endpoints


def build_auth_manifest() -> dict[str, object]:
    """Build the auth manifest listing every public endpoint and its auth posture."""
    iface = json.loads(INTERFACE_JSON.read_text(encoding="utf-8"))
    functions = iface.get("functions", {})
    auth_matrix = parse_auth_matrix()
    lib_info = parse_lib_endpoints()
    harness = load_harness_results()

    entries: list[dict[str, object]] = []
    unauthenticated_writers: list[str] = []

    for endpoint in sorted(functions):
        info = lib_info.get(endpoint, {})
        body = info.get("body", "")
        auth = auth_matrix.get(endpoint)

        has_require_auth = (
            ".require_auth" in body
            or "get_admin" in body
            or "check_role" in body
            or (auth is not None and auth not in {"public", "public-read"})
        )

        harness_entry = harness.get(endpoint, {})
        harness_wrote = bool(harness_entry.get("wrote_storage", False))
        harness_succeeded = bool(harness_entry.get("succeeded", False))

        mutates = auth != "public-read" and (
            harness_wrote
            or info.get("mutates_direct", "yes").startswith("yes")
        )

        writes_without_auth = mutates and not has_require_auth
        if writes_without_auth:
            unauthenticated_writers.append(endpoint)

        entries.append(
            {
                "endpoint": endpoint,
                "module": info.get("module", "lib"),
                "requires_auth": has_require_auth,
                "writes_storage": mutates,
                "writes_without_auth": writes_without_auth,
                "harness_succeeded_without_auth": harness_succeeded,
                "allow_listed": endpoint in ALLOW_LIST,
            }
        )

    return {
        "generated_from": "interface/interface.json",
        "endpoint_count": len(entries),
        "unauthenticated_writers": sorted(unauthenticated_writers),
        "allow_list": {k: ALLOW_LIST[k] for k in sorted(ALLOW_LIST)},
        "endpoints": entries,
    }


def write_auth_manifest() -> int:
    manifest = build_auth_manifest()
    AUTH_MANIFEST.parent.mkdir(parents=True, exist_ok=True)
    AUTH_MANIFEST.write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(
        f"Wrote auth manifest for {manifest['endpoint_count']} endpoints to {AUTH_MANIFEST}"
    )
    return 0


def check_auth_manifest() -> int:
    """Fail if any unauthenticated writer is not allow-listed."""
    manifest = build_auth_manifest()
    offenders = [
        ep for ep in manifest["unauthenticated_writers"] if ep not in ALLOW_LIST
    ]
    if offenders:
        print(
            "ERROR: unauthenticated storage writers not in the allow-list:",
            file=sys.stderr,
        )
        for ep in offenders:
            print(f"  - {ep}", file=sys.stderr)
        print(
            "Add a `require_auth` path or add the endpoint to ALLOW_LIST in "
            "scripts/generate_endpoint_audit.py with a justification.",
            file=sys.stderr,
        )
        return 1
    print(
        f"Auth manifest OK: {len(manifest['unauthenticated_writers'])} allow-listed "
        f"unauthenticated writers across {manifest['endpoint_count']} endpoints."
    )
    return 0


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--auth-manifest",
        action="store_true",
        help="Generate docs/security/auth-manifest.json",
    )
    parser.add_argument(
        "--check-auth-manifest",
        action="store_true",
        help="Fail if any unauthenticated writer is not allow-listed",
    )
    args = parser.parse_args()

    if args.check_auth_manifest:
        sys.exit(check_auth_manifest())
    if args.auth_manifest:
        sys.exit(write_auth_manifest())

    rows = build_rows()
    lines = [
        "# Endpoint Surface Audit (`interface/interface.json`)",
        "",
        f"Generated from `interface/interface.json` ({len(rows)} public endpoints), cross-referenced with `contracts/price-oracle/src/lib.rs` and [docs/security/endpoint-authority-matrix.md](security/endpoint-authority-matrix.md).",
        "",
        "| Endpoint | Module | Mutates state? | Requires auth? | Original issue |",
        "|---|---|---|---|---|",
    ]
    for endpoint, module, mutates, auth, issue in rows:
        lines.append(f"| `{endpoint}` | `{module}` | {mutates} | {auth} | {issue} |")
    lines.append("")
    OUT_MD.write_text("\n".join(lines), encoding="utf-8")
    print(f"Wrote {len(rows)} rows to {OUT_MD}")


if __name__ == "__main__":
    main()
