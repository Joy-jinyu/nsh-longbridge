#!/usr/bin/env python3
"""Prints, one per line, the source directory and the version of one of the crates this crate
depends on, and Cargo's target directory.

The Swift module, the C headers and the Java runtime are in NSH's platform crates: the build
scripts take them from where Cargo checked them out, so they need no checkout of NSH. One call
answers all a script asks, as `cargo metadata` is not quick.

Usage: nsh-crate-dir.py <crate>
"""
import json
import os
import subprocess
import sys

name = sys.argv[1]
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked"], cwd=root
    )
)
for package in meta["packages"]:
    if package["name"] == name:
        print(os.path.dirname(package["manifest_path"]))
        print(package["version"])
        print(meta["target_directory"])
        sys.exit(0)
sys.exit(f"{name} is not a dependency")
