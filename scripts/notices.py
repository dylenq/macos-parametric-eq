#!/usr/bin/env python3
"""Writes THIRD-PARTY-NOTICES.txt: the copyright and license notices of everything built into EQ.app.

  scripts/notices.py          regenerate the file (after changing dependencies)
  scripts/notices.py --check  fail if the file does not list the crates EQ links now (CI)

Most crates ship their license files. The rest, and code whose notice the crate metadata does not
mention, come from licenses/. Standard library only.
"""
import html
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "THIRD-PARTY-NOTICES.txt"
EXTRA = ROOT / "licenses"
TARGETS = ("aarch64-apple-darwin", "x86_64-apple-darwin")
NAMES = ("license", "licence", "copying", "notice", "unlicense", "copyright")
RULE = "=" * 88

# Crates without a license file of their own: repository -> texts copied from it.
BY_REPO = {
    "github.com/AccessKit/accesskit": ["accesskit-MIT.txt", "accesskit-APACHE.txt"],
    "github.com/madsmtm/objc2": ["objc2-MIT.txt"],
    "github.com/emilk/egui": ["egui-MIT.txt"],
    "github.com/aclysma/profiling": ["profiling-MIT.txt"],
}
# Dependencies of the Rust standard library that end up in a macOS binary.
STD_CRATES = ("addr2line", "adler2", "cfg-if", "compiler_builtins", "gimli", "hashbrown", "libc",
              "memchr", "miniz_oxide", "object", "rustc-demangle")


def run(*args):
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def linked():
    """(name, version) of every crate linked into the app, on either architecture."""
    found = set()
    for target in TARGETS:
        tree = run("cargo", "tree", "--locked", "-e", "normal,no-proc-macro", "--target", target,
                   "--prefix", "none", "-f", "{p}")
        for line in tree.splitlines():
            name, version = line.split()[:2]
            if name != "eq":
                found.add((name, version.lstrip("v")))
    return found


def text(path):
    return path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip("\n")


def crate_texts(package):
    folder = Path(package["manifest_path"]).parent
    files = sorted(p for p in folder.iterdir() if p.is_file() and p.name.lower().startswith(NAMES))
    if files:
        return [text(p) for p in files]
    if package["name"] == "dispatch":  # Its repository has no license file, only `license = "MIT"`.
        return ["Copyright (c) Steven Sheldon\n\n" + text(EXTRA / "accesskit-MIT.txt")]
    repo = re.sub(r"^https?://", "", package["repository"] or "")
    for prefix, names in BY_REPO.items():
        if repo.startswith(prefix):
            return [text(EXTRA / n) for n in names]
    sys.exit(f"notices.py: no license text for {package['name']} {package['version']}; add one to licenses/")


def std_notices():
    """The standard library's own notices, from the toolchain that builds EQ."""
    page = Path(run("rustc", "--print", "sysroot").strip()) / "share/doc/rust/COPYRIGHT-library.html"
    source = page.read_text(encoding="utf-8")

    def plain(part):
        part = re.sub(r"<(script|style).*?</\1>", "", part, flags=re.S)
        part = html.unescape(re.sub(r"<[^>]+>", "", part))
        lines = [line.rstrip() for line in part.split("\n")]
        return re.sub(r"\n{3,}", "\n\n", "\n".join(lines)).strip()

    in_tree, _, rest = source[source.index('<h2 id="in-tree-files">'):].partition('<h2 id="out-of-tree-dependencies">')
    parts = [plain(in_tree)]
    found = set()
    for block in re.split(r"(?=<h3)", rest)[1:]:
        title = plain(re.search(r"<h3[^>]*>(.*?)</h3>", block, re.S).group(1)).lstrip("\U0001f4e6 ")
        name = title.rsplit("-", 1)[0]
        if name in STD_CRATES:
            found.add(name)
            parts.append(plain(block).lstrip("\U0001f4e6 "))
    if not {"gimli", "hashbrown", "libc"} <= found:
        sys.exit("notices.py: the layout of COPYRIGHT-library.html changed")
    return parts


def section(title, body):
    return f"{RULE}\n{title}\n{RULE}\n\n{body}\n"


def generate(crates):
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))
    packages = sorted((p for p in metadata["packages"] if (p["name"], p["version"]) in crates),
                      key=lambda p: (p["name"], p["version"]))
    # Many crates carry the same text, so each distinct one is printed once with its crates.
    users, bodies = {}, {}
    for package in packages:
        for body in crate_texts(package):
            key = " ".join(body.split())
            bodies.setdefault(key, body)
            users.setdefault(key, []).append(f"{package['name']} {package['version']}")
    fonts = next(Path(p["manifest_path"]).parent / "fonts" for p in packages if p["name"] == "epaint_default_fonts")

    out = ["EQ is free software under the GNU General Public License, version 3 (see LICENSE).\n"
           "Source code: https://github.com/dylenq/macos-parametric-eq\n\n"
           "It includes the third-party software and fonts below. They stay under their own licenses,\n"
           "printed here with their copyright notices. The bundled fonts are not covered by EQ's license.\n",
           section("Components", "\n".join(
               f"{p['name']} {p['version']}  ({p['license']})  {p['repository'] or ''}".rstrip() for p in packages))]
    for title, name in (
        ("Font: Ubuntu Light. Copyright 2011 Canonical Ltd.", "UFL.txt"),
        ("Font: Noto Emoji. Copyright 2013 Google Inc.", "OFL.txt"),
        ("Font: Hack", "Hack-Regular.txt"),
        ("Font: emoji-icon-font", "emoji-icon-font-mit-license.txt"),
    ):
        out.append(section(title, text(fonts / name)))
    for title, name in (
        ("AccessKit: parts derived from Chromium", "accesskit-chromium.txt"),
        ("winit: parts derived from W3C specifications", "winit-w3c.txt"),
        ("cursor-icon: parts derived from W3C specifications", "cursor-icon-w3c.txt"),
        ("vello_common, vello_cpu: parts translated from Skia", "skia.txt"),
        ("vello_cpu: parts adapted from tiny-skia", "tiny-skia.txt"),
    ):
        out.append(section(title, text(EXTRA / name)))
    for key in sorted(bodies, key=lambda k: users[k][0]):
        out.append(section("License of: " + ", ".join(users[key]), bodies[key]))
    out.append(section("The Rust Standard Library", "\n\n".join(std_notices())))
    return "\n".join(out)


def main():
    crates = linked()
    if sys.argv[1:] == ["--check"]:
        listed = set(re.findall(r"^(\S+) (\d\S*)  \(", OUT.read_text(encoding="utf-8"), re.M))
        if listed != crates:
            print("THIRD-PARTY-NOTICES.txt is out of date; run python3 scripts/notices.py", file=sys.stderr)
            for name, version in sorted(crates ^ listed):
                print(f"  {'missing' if (name, version) in crates else 'no longer used'}: {name} {version}", file=sys.stderr)
            sys.exit(1)
        print(f"notices: {len(crates)} crates listed")
        return
    OUT.write_text(generate(crates), encoding="utf-8")
    print(f"notices: {len(crates)} crates, {OUT.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
