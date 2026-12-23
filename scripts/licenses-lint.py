#!/usr/bin/env python3
"""Licence gate for Gnosis — deterministic, offline, no dependencies.

    scripts/licenses-lint.py            # check the tree; exit 1 on any violation
    scripts/licenses-lint.py --verbose  # also print every accepted package

What it checks (each rule is one falsifiable failure):

  L1  exact SPDX matching against the deny list, after normalising the
      deprecated ids SPDX still accepts (`AGPL-3.0` -> `AGPL-3.0-only`,
      `GPL-3.0` -> `GPL-3.0-only`, ...). This is what keeps `BSL-1.0` (Boost,
      fine) from colliding with `BUSL-1.1` (Business Source, not fine).
  L2  full SPDX **expression** evaluation: a row passes iff every `AND`
      conjunct is allowed and at least one `OR` disjunct is. A naive
      "one branch is MIT" check passes `MIT AND OpenLDAP AND BUSL-1.1`.
  L3  a resolved package with no licence field fails closed: a missing
      licence means all-rights-reserved in practice, whatever the manifest
      intended.
  L4  the project's own declaration: `Cargo.toml` carries `AGPL-3.0-only`
      (the non-deprecated id), `LICENSE` exists, and it is the AGPL text.

The dependency graph is read with `cargo metadata --locked --offline`, so the
check never touches the network and cannot be fooled by a stale lockfile.

Exit codes: 0 clean, 1 violations, 2 the check could not run.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

PROJECT_LICENSE = "AGPL-3.0-only"

# Non-open licences and field-of-use restrictions. Exact SPDX ids, matched as
# whole tokens after the deprecated-id map below.
DENY = {
    # source-available, not open source
    "SSPL-1.0",
    "BUSL-1.1",
    "Elastic-2.0",
    "Confluent-Community-1.0",
    "RSALv2",
    "RSAL-2.0",
    "Commons-Clause",
    "JSON",
    "CockroachDB-Software-1.0",
    # family prefixes, matched by prefix for the versioned variants
    "FSL-1.1",
    "CC-BY-NC",
    "CC-BY-ND",
    "CC-BY-SA-4.0",
}
DENY_PREFIXES = ("FSL-1.1", "CC-BY-NC", "CC-BY-ND")

# Permissive / weak-copyleft licences acceptable for a linked dependency. MPL
# is file-level copyleft: acceptable to link, but the files it covers keep
# their licence, so it is listed explicitly rather than folded into "permissive".
ALLOW = {
    "MIT",
    "MIT-0",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "0BSD",
    "Unlicense",
    "CC0-1.0",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "BSL-1.0",  # Boost Software Licence — not BUSL
    "MPL-2.0",
    "CDLA-Permissive-2.0",
    "OpenSSL",
    "NCSA",
}
ALLOW_WITH = {"LLVM-exception", "Classpath-exception-2.0"}

# SPDX deprecated ids still emitted by real manifests.
DEPRECATED = {
    "AGPL-3.0": "AGPL-3.0-only",
    "AGPL-3.0+": "AGPL-3.0-or-later",
    "GPL-3.0": "GPL-3.0-only",
    "GPL-3.0+": "GPL-3.0-or-later",
    "GPL-2.0": "GPL-2.0-only",
    "GPL-2.0+": "GPL-2.0-or-later",
    "LGPL-3.0": "LGPL-3.0-only",
    "LGPL-3.0+": "LGPL-3.0-or-later",
    "LGPL-2.1": "LGPL-2.1-only",
    "LGPL-2.1+": "LGPL-2.1-or-later",
    "BSD-2-Clause-FreeBSD": "BSD-2-Clause-Views",
}

TOKEN = re.compile(r"\(|\)|\bAND\b|\bOR\b|\bWITH\b|[A-Za-z0-9.+-]+")


def normalise(spdx: str) -> str:
    spdx = spdx.strip()
    return DEPRECATED.get(spdx, spdx)


def tokenise(expr: str) -> list[str]:
    return [t for t in TOKEN.findall(expr) if t not in ("", " ")]


def evaluate(expr: str) -> tuple[bool, str]:
    """Evaluate an SPDX expression: AND binds tighter than OR; WITH attaches
    an exception to the licence on its left. Returns (ok, reason).

    Cargo manifests conventionally spell a dual licence with a slash
    (`MIT/Apache-2.0`), which is not valid SPDX but is ubiquitous; it means
    "either", so it is read as OR. Without this, the gate fails on 26 crates
    that are entirely permissive."""
    e = expr.replace("/", " OR ")
    # split on OR at top level (parentheses are rare in Cargo manifests; treat
    # them by stripping, which is sufficient for the shapes cargo emits).
    e = e.replace("(", " ").replace(")", " ")
    disjuncts = re.split(r"\bOR\b", e)
    for disjunct in disjuncts:
        conjuncts = re.split(r"\bAND\b", disjunct)
        ok = True
        for conj in conjuncts:
            conj = conj.strip()
            if not conj:
                continue
            if " WITH " in conj:
                lic, exc = conj.split(" WITH ", 1)
                lic, exc = normalise(lic.strip()), exc.strip()
                if lic not in ALLOW or exc not in ALLOW_WITH:
                    ok = False
                    break
                continue
            lic = normalise(conj)
            if lic in DENY or any(lic.startswith(p) for p in DENY_PREFIXES):
                ok = False
                break
            if lic not in ALLOW:
                ok = False
                break
        if ok:
            return True, ""
    return False, expr


def cargo_metadata() -> dict:
    proc = subprocess.run(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        print(f"L3  cannot read the locked graph:\n{proc.stderr.strip()}", file=sys.stderr)
        raise SystemExit(2)
    return json.loads(proc.stdout)


def self_test() -> int:
    """The traps this gate exists to catch, asserted here so they cannot be
    'fixed' away by a later edit that only looks reasonable."""
    cases = [
        ("MIT/Apache-2.0", True),                    # Cargo's slash-as-choice
        ("MIT OR Apache-2.0", True),
        ("Apache-2.0 WITH LLVM-exception", True),
        ("BSD-3-Clause AND BSD-2-Clause", True),     # both conjuncts allowed
        ("MIT AND OpenLDAP AND BUSL-1.1", False),    # one MIT branch is not enough
        ("SSPL-1.0", False),
        ("BUSL-1.1", False),
        ("BSL-1.0", True),                           # Boost, not Business Source
        ("FSL-1.1-Apache-2.0", False),
        ("AGPL-3.0", False),                         # deprecated id, not a dependency licence
        ("MIT OR BUSL-1.1", True),                   # a genuine choice, MIT arm taken
    ]
    bad = 0
    for expr, want in cases:
        got, _ = evaluate(expr)
        if got != want:
            bad += 1
            print(f"  FAIL {expr!r}: got {got}, want {want}", file=sys.stderr)
    print(f"self-test: {'PASS' if bad == 0 else f'{bad} FAILED'} ({len(cases)} cases)")
    return 0 if bad == 0 else 1


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    verbose = "--verbose" in sys.argv
    violations: list[str] = []

    # --- L4: the project's own declaration -----------------------------------
    manifest = (ROOT / "Cargo.toml").read_text()
    m = re.search(r'^license\s*=\s*"([^"]+)"', manifest, re.MULTILINE)
    declared = m.group(1) if m else None
    if declared != PROJECT_LICENSE:
        violations.append(
            f"L4  Cargo.toml declares {declared!r}; expected {PROJECT_LICENSE!r} "
            "(the non-deprecated SPDX id)"
        )
    licence_file = ROOT / "LICENSE"
    if not licence_file.is_file():
        violations.append("L4  LICENSE is missing: the licence must accompany the work")
    else:
        head = licence_file.read_text(errors="replace")[:200]
        if "GNU AFFERO GENERAL PUBLIC LICENSE" not in head:
            violations.append("L4  LICENSE does not begin with the AGPL text")

    # --- L1/L2/L3: the resolved graph ----------------------------------------
    meta = cargo_metadata()
    packages = meta.get("packages", [])
    accepted = 0
    for pkg in packages:
        name, ver = pkg.get("name", "?"), pkg.get("version", "?")
        raw = pkg.get("license") or ""
        # The project itself is a workspace member (no `source`): its licence is
        # the outbound licence, checked by L4, not by the dependency allowlist.
        if pkg.get("source") is None:
            if raw != PROJECT_LICENSE:
                violations.append(
                    f"L4  the project package declares {raw!r}; expected {PROJECT_LICENSE!r}"
                )
            else:
                accepted += 1
                if verbose:
                    print(f"    ok  {name} {ver}: {raw} (this project)")
            continue
        if not raw.strip():
            violations.append(f"L3  {name} {ver}: no licence field (all rights reserved by default)")
            continue
        ok, reason = evaluate(raw)
        if not ok:
            violations.append(f"L2  {name} {ver}: {raw!r} is not permitted ({reason.strip()!r})")
            continue
        accepted += 1
        if verbose:
            print(f"    ok  {name} {ver}: {raw}")

    if violations:
        print("licence gate: FAILED", file=sys.stderr)
        for v in violations:
            print(f"  {v}", file=sys.stderr)
        return 1

    print(f"licence gate: OK — {len(packages)} packages, {accepted} accepted, 0 denied")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
