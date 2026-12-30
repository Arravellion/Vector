"""Print the tagged changelog section or the commits since the prior version."""
import re
import subprocess
import sys
from pathlib import Path


def section(tag):
    text = Path("CHANGELOG.md").read_text(encoding="utf-8-sig")
    for part in re.split(r"(?m)^##[ \t]+", text)[1:]:
        title, _, body = part.partition("\n")
        version = title.split()[0].strip("[]").removeprefix("v") if title.strip() else ""
        if version == tag.removeprefix("v"):
            body = re.sub(r"<!--.*?-->", "", body, flags=re.S).strip()
            if re.search(r"(?m)^[-*] +.*[a-zA-Z]{3}", body):
                return body
    return ""


def git(*args):
    return subprocess.check_output(["git", *args], encoding="utf-8", errors="replace").strip()


def changes():
    tags = git("tag", "--merged", "HEAD", "--sort=-version:refname").splitlines()
    previous = next((t for t in tags if re.fullmatch(r"v?[0-9]+[.][0-9]+[.][0-9]+", t)
                     and git("rev-list", "-1", "refs/tags/" + t, "--") != git("rev-parse", "HEAD")), None)
    span = "refs/tags/" + previous + "..HEAD" if previous else "HEAD"
    subjects = git("log", "--no-merges", "--format=%s", span, "--").splitlines()
    lines = []
    for message in dict.fromkeys(subjects):
        subject = re.sub(r"^(feat|fix|perf|refactor|chore|docs|ci|test)(?:[(][^)]*[)])?!?: +", "", message)
        if not subject.strip():
            continue
        safe = "".join(chr(92) + c if c in "\\`*_{}<>@[]" else c for c in subject[:240])
        lines.append("- " + safe)
    if not lines:
        lines = ["- Updated `" + f.replace("`", "") + "`." for f in
                 git("diff", "--name-only", span, "--").splitlines()] if previous else []
    if not lines:
        lines = ["- Repackaged the Windows x64 portable build with a new version and SHA-256 checksum."]
    return "\n".join(lines[:30])


if __name__ == "__main__":
    print("## What's new\n")
    print(section(sys.argv[1]) or changes())
