#!/usr/bin/env python3
"""Compare the pins in versions.toml with the latest releases.

Prints a Markdown report to stdout and exits:
    0  everything is current (no drift)
    10 drift detected (the workflow then opens/updates one tracking issue)

Data sources (the same a maintainer checks by hand):
    crates.io:      https://crates.io/api/v1/crates/<name>  -> crate.max_stable_version
    GitHub releases: https://api.github.com/repos/<owner>/<repo>/releases/latest

Only the checkable pins get compared automatically: `anchor` (crates.io
anchor-lang), `agave` (GitHub anza-xyz/agave), `litesvm.latest_version`
(crates.io litesvm). `solana_cli` and `rust` are informational and not
auto-compared (they move with Agave and the repo, respectively).

Usage: python exercises/scripts/check_versions.py [--offline]
"""
import json
import pathlib
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
VERSIONS = ROOT / "versions.toml"

UA = {"User-Agent": "rugproof-freshness-check"}


def get_json(url):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def crates_latest(name):
    return get_json(f"https://crates.io/api/v1/crates/{name}")["crate"]["max_stable_version"]


def gh_latest_tag(repo):
    return get_json(f"https://api.github.com/repos/{repo}/releases/latest")["tag_name"]


def parse_versions():
    """A tiny reader for the subset of TOML we wrote (sections + key=string)."""
    out = {}
    section = None
    for raw in VERSIONS.read_text(encoding="utf-8").splitlines():
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            section = line[1:-1].strip()
            out.setdefault(section, {})
            continue
        if "=" not in line:
            continue
        k, v = line.split("=", 1)
        out.setdefault(section or "", {})[k.strip()] = v.strip().strip('"')
    return out


CHECKS = [
    # (toml section, field, human name, resolver)
    ("tools.anchor", "version", "Anchor", lambda: crates_latest("anchor-lang")),
    ("tools.agave", "version", "Agave", lambda: gh_latest_tag("anza-xyz/agave").lstrip("v")),
    ("tools.litesvm", "latest_version", "LiteSVM (latest)", lambda: crates_latest("litesvm")),
]


def main():
    offline = "--offline" in sys.argv
    v = parse_versions()
    rows, drift = [], False
    for section, field, name, resolve in CHECKS:
        pinned = v.get(section, {}).get(field)
        if pinned is None:
            rows.append((name, "?", "missing pin", "ERROR"))
            drift = True
            continue
        if offline:
            rows.append((name, pinned, "not checked", "SKIP"))
            continue
        try:
            latest = resolve()
        except Exception as e:  # network error: report, do not crash the job
            rows.append((name, pinned, f"lookup failed: {e}", "ERROR"))
            drift = True
            continue
        status = "OK" if latest == pinned else "DRIFT"
        if latest != pinned:
            drift = True
        rows.append((name, pinned, latest, status))

    print("Versions freshness report\n")
    print("| Tool | Pinned | Latest | Status |")
    print("| --- | --- | --- | --- |")
    for name, pinned, latest, status in rows:
        print(f"| {name} | {pinned} | {latest} | {status} |")
    print()
    print(f"Source of truth: versions.toml (checked {v.get('', {}).get('checked', '?')}).")
    if drift:
        print("\nOne or more pins have drifted. Bump `versions.toml` and the matching")
        print("README/guide sentence after reading the release notes, then close the issue.")
        return 10
    print("\nAll pins are current.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
