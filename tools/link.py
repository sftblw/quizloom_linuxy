#!/usr/bin/env python3
"""Expand @response-file arguments and exec the NDK clang with a real argv.

dx (dioxus-cli) links Android binaries by proxying to the NDK clang through a
response file. clang's @file parser strips backslashes on Windows, so paths like
D:\\project\\... become D:project..., and the link fails. Expanding the file here
and handing clang a normal argument vector avoids that.
"""
import subprocess
import sys

CLANG = sys.argv[1]
args = []
for a in sys.argv[2:]:
    if a.startswith("@"):
        with open(a[1:], encoding="utf-8") as f:
            args.extend(line.strip().strip('"') for line in f if line.strip())
    else:
        args.append(a)

sys.exit(subprocess.call([CLANG, *args]))
