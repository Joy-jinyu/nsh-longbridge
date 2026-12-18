#!/usr/bin/env python3
"""Copies NSH's `[profile.release*]` into Cargo.toml, between `# BEGIN nsh-profile` and
`# END nsh-profile`, from the root manifest of the NSH commit this crate depends on.

Cargo reads profiles from the workspace's root only. NSH's SDK is built with its workspace's
profiles; this crate is another workspace, and without them the same code builds larger. Run it
after moving to another NSH commit.

Usage: scripts/sync-profile.py [--check]
  --check  compare only; exits 1 when they differ
"""
import os
import re
import subprocess
import sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
crate = subprocess.check_output(
    [sys.executable, os.path.join(root, "scripts", "nsh-crate-dir.py"), "nsh-core"], text=True
).splitlines()[0]
# A crate is at <NSH>/crates/<name>: the workspace's root is two levels up.
nsh_manifest = os.path.join(os.path.dirname(os.path.dirname(crate)), "Cargo.toml")

kept, keep = [], False
for line in open(nsh_manifest, encoding="utf-8"):
    header = re.match(r"\[([^\]]+)\]", line)
    if header:
        keep = header.group(1).startswith("profile.release")
    if keep and line.strip() and not line.lstrip().startswith("#"):
        kept.append(line.rstrip("\n"))
block = "\n".join(kept)

manifest = os.path.join(root, "Cargo.toml")
text = open(manifest, encoding="utf-8").read()
pattern = re.compile(r"(# BEGIN nsh-profile\n).*?(# END nsh-profile)", re.S)
if not pattern.search(text):
    sys.exit("Cargo.toml has no BEGIN / END nsh-profile markers")
updated = pattern.sub(lambda m: m.group(1) + block + "\n" + m.group(2), text)
if updated == text:
    print("the profiles are NSH's")
elif "--check" in sys.argv:
    sys.exit(f"the profiles differ from {nsh_manifest}: run scripts/sync-profile.py")
else:
    open(manifest, "w", encoding="utf-8").write(updated)
    print(f"copied the profiles of {nsh_manifest}")
