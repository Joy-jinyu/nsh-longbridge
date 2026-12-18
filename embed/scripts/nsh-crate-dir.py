#!/usr/bin/env python3
"""Prints the source directory (or the version) of one of the crates this crate depends on.

The Swift module, the C headers and the Java runtime are in NSH's platform crates: the build
scripts take them from where Cargo checked them out, so they need no checkout of NSH.

Usage: nsh-crate-dir.py <crate> [version]
       nsh-crate-dir.py --target-dir
"""
import json
import os
import subprocess
import sys

name = sys.argv[1]
want_version = len(sys.argv) > 2 and sys.argv[2] == "version"
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked"], cwd=root
    )
)
if name == "--target-dir":
    print(meta["target_directory"])
    sys.exit(0)
for package in meta["packages"]:
    if package["name"] == name:
        print(package["version"] if want_version else os.path.dirname(package["manifest_path"]))
        sys.exit(0)
sys.exit(f"{name} is not a dependency")
