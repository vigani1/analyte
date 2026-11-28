#!/usr/bin/env python3
"""Require every admin route and method to appear in the CLI mapping."""

from collections import Counter
from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[1]
ADMIN = ROOT / "crates/analyte/src/admin"
COMMANDS = ROOT / "docs/operations/commands.md"
METHODS = {"get", "post", "put", "delete", "patch", "head", "options", "trace", "connect"}
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|"(?:[^"\\]|\\.)*"|::|\w+|[^\s]', re.DOTALL)
ROW = re.compile(r'^\| ([A-Z]+) \| `([^`]+)` \| (.*?) \| (.*?)\|$', re.MULTILINE)
COMMAND_LIST = re.compile(r'`[^\x60]+`(?:, `[^\x60]+`)*')


def close(tokens, start):
    """Find the closing parenthesis of a call."""
    depth = 1
    for end in range(start + 1, len(tokens)):
        depth += (tokens[end] == "(") - (tokens[end] == ")")
        if depth == 0:
            return end
    raise ValueError("unclosed call in admin router")


def methods(tokens):
    """Read the first method (or Setup GET helper) and each chained method."""
    index = 0
    while index < len(tokens):
        name = tokens[index]
        index += 1
        while tokens[index] == "::":
            name = tokens[index + 1]
            index += 2
        if tokens[index] != "(" or name not in METHODS | {"step"}:
            raise ValueError(f"admin route uses an unrecognized method registration: {name}")
        yield "GET" if name == "step" else name.upper()
        index = close(tokens, index) + 1
        if index < len(tokens):
            if tokens[index] != ".":
                raise ValueError(f"expected a chained HTTP method, got {tokens[index]}")
            index += 1


def registered():
    """Discover registrations across the whole production admin module."""
    relay = (ADMIN / "setup/lab_apps/relay.rs").read_text(encoding="utf-8")
    relay_path = re.search(r'const PATH: &str = ("[^"]+");', relay)
    if not relay_path:
        raise ValueError("cannot find the lab-app CLI relay path")
    for file in sorted(ADMIN.rglob("*.rs")):
        if "tests" in file.parts or file.name == "tests.rs":
            continue
        tokens = [
            token for token in TOKEN.findall(file.read_text(encoding="utf-8"))
            if not token.startswith(("//", "/*"))
        ]
        for index in range(len(tokens) - 2):
            if tokens[index] != "." or tokens[index + 2] != "(":
                continue
            call = tokens[index + 1]
            if call in {"nest", "nest_service", "route_service"}:
                raise ValueError(f"{file.name}: teach the CLI check about .{call}()")
            if call != "route":
                continue
            arguments = tokens[index + 3:close(tokens, index + 2)]
            comma = arguments.index(",")
            path = arguments[:comma]
            if path == ["super", "::", "setup", "::", "COMMAND_LAB_APPS"]:
                path = [relay_path[1]]
            if len(path) != 1 or not path[0].startswith('"/'):
                raise ValueError(f"{file.name}: unrecognized route path {''.join(path)}")
            registration = arguments[comma + 1:]
            if registration[-1] == ",":
                registration.pop()
            for method in methods(registration):
                yield method, path[0][1:-1]


def main():
    rows = ROW.findall(COMMANDS.read_text(encoding="utf-8"))
    documented = Counter((method, path) for method, path, _, _ in rows)
    actual = Counter(registered())
    errors = []
    for method, path, commands, notes in rows:
        if not COMMAND_LIST.fullmatch(commands) and not (commands == "—" and notes.strip()):
            errors.append(f"{method} {path}: give a terminal command or explain the browser-only purpose")
    for method, path in sorted(actual - documented):
        errors.append(f"{method} {path}: missing from the CLI mapping in {COMMANDS.name}")
    for method, path in sorted(documented - actual):
        errors.append(f"{method} {path}: extra row in the CLI mapping in {COMMANDS.name}")
    if errors:
        print("\n".join(errors))
        return 1
    print(f"Admin CLI mapping passed ({actual.total()} route methods)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
