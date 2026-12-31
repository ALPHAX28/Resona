#!/usr/bin/env python3
"""Compute next SemVer release tag and categorized Markdown release notes for Resona."""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

SEMVER_TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")
CONVENTIONAL_RE = re.compile(r"^([a-zA-Z]+)(?:\(([^)]*)\))?(!)?:\s*(.+)$")
REMOVAL_WORD_RE = re.compile(r"\b(remove|removed|delete|deleted|drop|dropped|deprecate|deprecated)\b", re.IGNORECASE)


def git(*args: str) -> str:
    res = subprocess.run(
        ["git", *args],
        check=True,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    return res.stdout.strip()


def find_latest_semver_tag() -> str:
    out = git("tag", "--merged", "HEAD", "--list", "v[0-9]*.[0-9]*.[0-9]*", "--sort=-v:refname")
    for line in out.splitlines():
        candidate = line.strip()
        if SEMVER_TAG_RE.match(candidate):
            return candidate
    return ""


def head_tags() -> set[str]:
    out = git("tag", "--points-at", "HEAD")
    return {line.strip() for line in out.splitlines() if line.strip()}


def get_commits(prev_tag: str) -> list[tuple[str, str, str]]:
    rev_range = f"{prev_tag}..HEAD" if prev_tag else "HEAD"
    fmt = "%h%x1f%s%x1f%b%x1e"
    out = git("log", "--no-merges", f"--pretty=format:{fmt}", rev_range)
    commits: list[tuple[str, str, str]] = []
    for record in out.split("\x1e"):
        record = record.strip()
        if not record:
            continue
        parts = record.split("\x1f", 2)
        if len(parts) < 2:
            continue
        sha = parts[0].strip()
        subject = parts[1].strip()
        body = parts[2].strip() if len(parts) > 2 else ""
        if sha and subject:
            commits.append((sha, subject, body))
    return commits


def bump_version(prev_tag: str, commits: list[tuple[str, str, str]]) -> tuple[int, int, int]:
    if not prev_tag:
        return (1, 0, 0)
    m = SEMVER_TAG_RE.match(prev_tag)
    if not m:
        return (1, 0, 0)
    major, minor, patch = int(m.group(1)), int(m.group(2)), int(m.group(3))

    has_major = False
    has_minor = False
    for _, subject, body in commits:
        if "BREAKING CHANGE" in body or "BREAKING-CHANGE" in body:
            has_major = True
            break
        cm = CONVENTIONAL_RE.match(subject)
        if cm:
            ctype = cm.group(1).lower()
            bang = cm.group(3)
            if bang == "!":
                has_major = True
                break
            if ctype == "feat":
                has_minor = True
        elif subject.lower().startswith("breaking"):
            has_major = True
            break

    if has_major:
        return (major + 1, 0, 0)
    if has_minor:
        return (major, minor + 1, 0)
    return (major, minor, patch + 1)


def parse_version_override(raw: str) -> tuple[int, int, int]:
    cleaned = raw.strip()
    if not cleaned.startswith("v"):
        cleaned = f"v{cleaned}"
    m = SEMVER_TAG_RE.match(cleaned)
    if not m:
        raise ValueError(f"Invalid version_override '{raw}'; expected X.Y.Z or vX.Y.Z")
    return (int(m.group(1)), int(m.group(2)), int(m.group(3)))


def extract_unreleased_changelog(changelog_path: Path) -> str:
    if not changelog_path.is_file():
        return ""
    text = changelog_path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()
    inside = False
    collected: list[str] = []
    for line in lines:
        if re.match(r"^##\s+Unreleased\b", line.strip(), re.IGNORECASE):
            inside = True
            continue
        if inside:
            if line.startswith("## ") or line.strip() == "---":
                break
            collected.append(line)
    return "\n".join(collected).strip()


def categorize_commits(commits: list[tuple[str, str, str]]) -> dict[str, list[str]]:
    buckets: dict[str, list[str]] = {
        "Features": [],
        "Improvements & Changes": [],
        "Bug Fixes": [],
        "Removed": [],
        "Documentation & Maintenance": [],
        "Other Changes": [],
    }
    for sha, subject, _ in commits:
        cm = CONVENTIONAL_RE.match(subject)
        if cm:
            ctype = cm.group(1).lower()
            scope = cm.group(2)
            desc = cm.group(4).strip()
            prefix = f"**{scope}:** " if scope else ""
            entry = f"- {prefix}{desc} (`{sha}`)"
            if ctype == "feat":
                buckets["Features"].append(entry)
            elif ctype == "fix":
                buckets["Bug Fixes"].append(entry)
            elif ctype in {"remove", "revert"}:
                buckets["Removed"].append(entry)
            elif ctype in {"perf", "refactor", "style", "build"}:
                if REMOVAL_WORD_RE.search(desc) and ctype == "refactor":
                    buckets["Removed"].append(entry)
                else:
                    buckets["Improvements & Changes"].append(entry)
            elif ctype in {"docs", "chore", "ci", "test"}:
                buckets["Documentation & Maintenance"].append(entry)
            else:
                buckets["Other Changes"].append(entry)
        else:
            entry = f"- {subject} (`{sha}`)"
            if REMOVAL_WORD_RE.search(subject):
                buckets["Removed"].append(entry)
            else:
                buckets["Other Changes"].append(entry)
    return buckets


def build_release_notes(
    tag: str,
    prev_tag: str,
    commits: list[tuple[str, str, str]],
    repo: str,
    changelog_highlights: str,
) -> str:
    sections: list[str] = [f"## Resona `{tag}`", ""]

    if changelog_highlights:
        sections.extend([changelog_highlights, ""])
    else:
        buckets = categorize_commits(commits)
        primary_keys = ("Features", "Improvements & Changes", "Bug Fixes", "Removed")
        has_primary = any(buckets[k] for k in primary_keys)
        keys_to_emit = primary_keys if has_primary else tuple(buckets.keys())
        for title in keys_to_emit:
            items = buckets[title]
            if items:
                sections.append(f"### {title}")
                sections.extend(items)
                sections.append("")

    if prev_tag and repo:
        sections.append(f"**Full Changelog**: https://github.com/{repo}/compare/{prev_tag}...{tag}")
        sections.append("")
    elif repo:
        sections.append(f"**Repository**: https://github.com/{repo}")
        sections.append("")

    return "\n".join(sections).strip() + "\n"


def write_outputs(outputs_path: str | None, data: dict[str, str]) -> None:
    if not outputs_path:
        return
    with open(outputs_path, "a", encoding="utf-8") as f:
        for k, v in data.items():
            f.write(f"{k}={v}\n")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version-override", default="")
    parser.add_argument("--notes-out", default="release_notes.md")
    parser.add_argument("--event-name", default=os.environ.get("GITHUB_EVENT_NAME", "push"))
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "ALPHAX28/Resona"))
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    prev_tag = find_latest_semver_tag()
    points_at = head_tags()
    override = args.version_override.strip()

    if not override and args.event_name != "workflow_dispatch" and prev_tag and prev_tag in points_at:
        print(f"HEAD is already tagged {prev_tag}; skipping duplicate release.")
        if not args.dry_run:
            write_outputs(os.environ.get("GITHUB_OUTPUT"), {"skip": "true", "prev_tag": prev_tag})
        return 0

    commits = get_commits(prev_tag)
    if override:
        major, minor, patch = parse_version_override(override)
    else:
        major, minor, patch = bump_version(prev_tag, commits)

    version = f"{major}.{minor}.{patch}"
    tag = f"v{version}"
    android_code = major * 10000 + minor * 100 + patch

    highlights = extract_unreleased_changelog(Path("CHANGELOG.md"))
    notes = build_release_notes(tag, prev_tag, commits, args.repo, highlights)

    if args.dry_run:
        print(f"prev_tag={prev_tag!r} version={version} tag={tag} android_version_code={android_code}")
        print("--- RELEASE NOTES ---")
        print(notes)
        return 0

    Path(args.notes_out).write_text(notes, encoding="utf-8")
    write_outputs(
        os.environ.get("GITHUB_OUTPUT"),
        {
            "skip": "false",
            "version": version,
            "tag": tag,
            "prev_tag": prev_tag,
            "android_version_code": str(android_code),
        },
    )
    print(f"Prepared release {tag} (prev: {prev_tag or 'none'}, commits: {len(commits)}, android code: {android_code})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
