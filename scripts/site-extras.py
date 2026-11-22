#!/usr/bin/env python3
"""Generate the machine-readable extras of the docs/ site (stdlib only).

Run from the repository root after changing the site:

    python3 scripts/site-extras.py

It writes, idempotently and deterministically:
  - a Markdown mirror next to every indexable page (docs/**/index.html.md)
  - docs/llms-full.txt (the llms.txt header block plus every mirror)
  - docs/sitemap.xml (indexable pages only, lastmod from git)
It also inserts <link rel="alternate" type="text/markdown"> after each page's
canonical link, then validates the result and exits non-zero on any problem.
docs/llms.txt itself is hand-written; this script only validates it.
"""
import datetime
import html as htmllib
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
BASE = "https://dylenq.github.io/macos-parametric-eq/"
ALT_LINK = '<link rel="alternate" type="text/markdown" href="index.html.md">'

VOID = {"img", "br", "source", "meta", "link", "hr", "input", "wbr"}
SKIP = {"script", "style", "nav", "footer", "head", "noscript", "template"}
BLOCK = {"p", "ul", "ol", "table", "details", "div", "pre", "header", "article",
         "main", "section", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "hr",
         "figure", "aside"}


class Fail(Exception):
    pass


# ---------------------------------------------------------------- DOM


class Node:
    def __init__(self, tag, attrs):
        self.tag = tag
        self.attrs = dict(attrs)
        self.children = []

    def find(self, tag):
        for c in self.children:
            if isinstance(c, Node):
                if c.tag == tag:
                    return c
                r = c.find(tag)
                if r:
                    return r
        return None


class TreeBuilder(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.root = Node("#root", [])
        self.stack = [self.root]

    def handle_starttag(self, tag, attrs):
        node = Node(tag, attrs)
        self.stack[-1].children.append(node)
        if tag not in VOID:
            self.stack.append(node)

    def handle_startendtag(self, tag, attrs):
        self.stack[-1].children.append(Node(tag, attrs))

    def handle_endtag(self, tag):
        if tag in VOID:
            return
        for i in range(len(self.stack) - 1, 0, -1):
            if self.stack[i].tag == tag:
                del self.stack[i:]
                return

    def handle_data(self, data):
        self.stack[-1].children.append(data)


def parse(src):
    tb = TreeBuilder()
    tb.feed(src)
    tb.close()
    return tb.root


def text_of(node):
    if isinstance(node, str):
        return node
    return "".join(text_of(c) for c in node.children)


# ---------------------------------------------------------------- Markdown


def collapse(s):
    return re.sub(r"\s+", " ", s)


def wrap(marker, s):
    core = s.strip()
    if not core:
        return s
    lead = " " if s[:1].isspace() else ""
    trail = " " if s[-1:].isspace() else ""
    return f"{lead}{marker}{core}{marker}{trail}"


def esc(s):
    s = s.replace("\\", "\\\\").replace("*", "\\*").replace("`", "\\`")
    return s.replace("<", "\\<")


class Converter:
    def __init__(self, page_url):
        self.page_url = page_url

    def absolute(self, href):
        return urljoin(self.page_url, href.strip())

    # inline ----------------------------------------------------------
    def inline(self, node):
        if isinstance(node, str):
            return esc(collapse(node))
        t = node.tag
        if t in SKIP:
            return ""
        if t == "br":
            return "\\\n"
        if t == "img":
            src = node.attrs.get("src")
            if not src:
                return ""
            alt = collapse(node.attrs.get("alt") or "").strip()
            return f"![{alt}]({self.absolute(src)})"
        if t == "picture":
            img = node.find("img")
            return self.inline(img) if img else ""
        inner = "".join(self.inline(c) for c in node.children)
        if t in ("b", "strong"):
            return wrap("**", inner)
        if t in ("em", "i"):
            return wrap("*", inner)
        if t == "code":
            raw = collapse(text_of(node)).strip()
            if not raw:
                return ""
            fence = "`" * (max([len(m) for m in re.findall(r"`+", raw)] + [0]) + 1)
            pad = " " if raw.startswith("`") or raw.endswith("`") else ""
            return f"{fence}{pad}{raw}{pad}{fence}"
        if t == "a":
            href = node.attrs.get("href")
            label = inner.strip()
            if not href or not label:
                return inner
            return f"[{label}]({self.absolute(href)})"
        return inner

    def clean_inline(self, nodes):
        s = "".join(self.inline(n) for n in nodes)
        s = re.sub(r" +", " ", s)
        s = re.sub(r" *\\\n *", "\\\n", s)
        return s.strip()

    # blocks ----------------------------------------------------------
    def blocks(self, children):
        """Return a list of (kind, text) blocks; kind is 'list' or 'other'."""
        out, buf = [], []

        def flush():
            s = self.clean_inline(buf)
            buf.clear()
            if s:
                out.append(("other", s))

        for c in children:
            if isinstance(c, str):
                buf.append(c)
                continue
            t = c.tag
            if t in SKIP:
                continue
            if t == "img" and "icon" in (c.attrs.get("class") or "").split():
                continue
            if t not in BLOCK:
                buf.append(c)
                continue
            flush()
            out.extend(self.block(c))
        flush()
        return out

    def block(self, node):
        t = node.tag
        if re.fullmatch(r"h[1-6]", t):
            s = self.clean_inline(node.children)
            return [("other", "#" * int(t[1]) + " " + s)] if s else []
        if t == "p":
            s = self.clean_inline(node.children)
            return [("other", s)] if s else []
        if t in ("ul", "ol"):
            s = self.list(node)
            return [("list", s)] if s else []
        if t == "table":
            s = self.table(node)
            return [("other", s)] if s else []
        if t == "details":
            summary = next((c for c in node.children
                            if isinstance(c, Node) and c.tag == "summary"), None)
            rest = [c for c in node.children if c is not summary]
            out = []
            if summary is not None:
                q = self.clean_inline(summary.children)
                if q:
                    out.append(("other", "### " + q))
            return out + self.blocks(rest)
        if t == "pre":
            raw = text_of(node).strip("\n")
            fence = "`" * max(3, max([len(m) for m in re.findall(r"`+", raw)] + [0]) + 1)
            return [("other", f"{fence}\n{raw}\n{fence}")]
        if t == "blockquote":
            inner = "\n\n".join(b for _, b in self.blocks(node.children))
            q = "\n".join(("> " + ln).rstrip() for ln in inner.split("\n"))
            return [("other", q)] if inner else []
        if t == "hr":
            return [("other", "---")]
        return self.blocks(node.children)  # div, header, article, main, ...

    def list(self, node):
        ordered = node.tag == "ol"
        items = [c for c in node.children if isinstance(c, Node) and c.tag == "li"]
        lines = []
        for i, li in enumerate(items, 1):
            marker = f"{i}. " if ordered else "- "
            parts = self.blocks(li.children)
            if not parts:
                continue
            text = parts[0][1]
            for kind, b in parts[1:]:
                text += ("\n" if kind == "list" else "\n\n") + b
            pad = " " * len(marker)
            text = "\n".join(ln if (j == 0 or not ln) else pad + ln
                             for j, ln in enumerate(text.split("\n")))
            lines.append(marker + text)
        return "\n".join(lines)

    def table(self, node):
        rows = []

        def collect(n):
            for c in n.children:
                if isinstance(c, Node):
                    if c.tag == "tr":
                        rows.append([x for x in c.children
                                     if isinstance(x, Node) and x.tag in ("td", "th")])
                    elif c.tag in ("thead", "tbody", "tfoot"):
                        collect(c)

        collect(node)
        if not rows:
            return ""

        def cell(c):
            return self.clean_inline(c.children).replace("\n", " ").replace("|", "\\|")

        grid = [[cell(c) for c in r] for r in rows]
        width = max(len(r) for r in grid)
        grid = [r + [""] * (width - len(r)) for r in grid]

        def line(r):
            return "| " + " | ".join(r) + " |"

        out = [line(grid[0]), line(["---"] * width)] + [line(r) for r in grid[1:]]
        return "\n".join(out)


# ---------------------------------------------------------------- pages


def head_info(src):
    desc = re.search(r'<meta\s+name="description"\s+content="([^"]*)"', src)
    robots = re.search(r'<meta\s+name="robots"\s+content="([^"]*)"', src, re.I)
    canon = re.findall(r'<link\s+rel="canonical"\s+href="([^"]*)"', src)
    return (
        htmllib.unescape(desc.group(1)) if desc else None,
        robots.group(1) if robots else "",
        [htmllib.unescape(c) for c in canon],
    )


def discover():
    """Indexable pages as (html path, expected canonical URL), home first."""
    pages = []
    for p in sorted(DOCS.rglob("index.html")):
        rel = p.relative_to(DOCS).parent.as_posix()
        url = BASE if rel == "." else f"{BASE}{rel}/"
        _, robots, canon = head_info(p.read_text(encoding="utf-8"))
        if "noindex" in robots.lower():
            continue
        if len(canon) != 1:
            raise Fail(f"{p.relative_to(ROOT)}: expected exactly one canonical link, found {len(canon)}")
        if canon[0] != url:
            raise Fail(f"{p.relative_to(ROOT)}: canonical {canon[0]!r} != expected {url!r}")
        pages.append((p, url))
    pages.sort(key=lambda x: (x[1] != BASE, x[1]))
    if not pages:
        raise Fail("no indexable pages found under docs/")
    return pages


def insert_alternate(path):
    raw = path.read_bytes().decode("utf-8")
    if 'type="text/markdown"' in raw:
        return False
    nl = "\r\n" if "\r\n" in raw else "\n"
    lines = raw.split(nl)
    idx = [i for i, ln in enumerate(lines) if 'rel="canonical"' in ln]
    if len(idx) != 1:
        raise Fail(f"{path}: cannot locate the single canonical line")
    lines.insert(idx[0] + 1, ALT_LINK)
    path.write_bytes(nl.join(lines).encode("utf-8"))
    return True


def mirror(path, url):
    src = path.read_text(encoding="utf-8")
    desc, _, _ = head_info(src)
    if not desc:
        raise Fail(f"{path}: no meta description")
    body = parse(src).find("body")
    if body is None:
        raise Fail(f"{path}: no <body>")
    main = body.find("main")
    if main is not None:
        # a <header> directly before <main> (hero with h1 and lede) belongs to the content
        roots = []
        kids = body.children
        mi = kids.index(main)
        for c in reversed(kids[:mi]):
            if isinstance(c, Node):
                if c.tag == "header":
                    roots.append(c)
                break
        roots.append(main)
    else:
        art = body.find("article")
        if art is None:
            raise Fail(f"{path}: neither <main> nor <article>")
        roots = [art]
    h1 = next((r.find("h1") for r in roots if r.find("h1")), None)
    if h1 is None:
        raise Fail(f"{path}: no <h1>")
    conv = Converter(url)
    title = conv.clean_inline(h1.children)
    h1.tag, h1.children = "removed-h1", []  # unknown empty tag renders nothing
    blocks = []
    for r in roots:
        blocks.extend(b for _, b in conv.blocks([r]))
    parts = [f"# {title}", "> " + collapse(desc).strip(), f"Source: {url}"] + blocks
    out = "\n\n".join(parts)
    out = re.sub(r"[ \t]+\n", "\n", out)
    out = re.sub(r"\n{3,}", "\n\n", out)
    return out.strip() + "\n"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True,
                          text=True, check=True).stdout.strip()


def lastmod(path):
    rel = path.relative_to(ROOT).as_posix()
    if git("status", "--porcelain", "--", rel):
        return datetime.date.today().isoformat()
    return git("log", "-1", "--format=%cs", "--", rel) or datetime.date.today().isoformat()


def write_if_changed(path, text):
    data = text.encode("utf-8")
    if not path.exists() or path.read_bytes() != data:
        path.write_bytes(data)


# ---------------------------------------------------------------- validation


def local_target(url):
    """Map a site URL to the docs/ file it must resolve to, or None if external."""
    if not url.startswith(BASE):
        return None
    rel = url[len(BASE):].split("#")[0].split("?")[0]
    if rel == "" or rel.endswith("/"):
        rel += "index.html"
    return DOCS / rel


def validate(pages):
    problems = []
    llms = (DOCS / "llms.txt").read_text(encoding="utf-8")
    for m in re.finditer(r"\[[^\]]*\]\(([^)\s]+)\)", llms):
        target = local_target(m.group(1))
        if target is not None and not target.is_file():
            problems.append(f"llms.txt: {m.group(1)} -> missing {target.relative_to(ROOT)}")
    for p, _ in pages:
        _, _, canon = head_info(p.read_text(encoding="utf-8"))
        if len(canon) != 1:
            problems.append(f"{p.relative_to(ROOT)}: {len(canon)} canonical links")
    try:
        tree = ET.parse(DOCS / "sitemap.xml")
        ns = "{http://www.sitemaps.org/schemas/sitemap/0.9}"
        locs = [e.text for e in tree.getroot().iter(ns + "loc")]
        if locs != [u for _, u in pages]:
            problems.append("sitemap.xml: loc list does not match the indexable pages")
        for e in tree.getroot().iter(ns + "lastmod"):
            if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", e.text or ""):
                problems.append(f"sitemap.xml: bad lastmod {e.text!r}")
    except ET.ParseError as e:
        problems.append(f"sitemap.xml: not valid XML ({e})")
    return problems


# ---------------------------------------------------------------- main


def main():
    pages = discover()
    inserted = [p.relative_to(ROOT).as_posix() for p, _ in pages if insert_alternate(p)]

    mirrors = []
    for p, url in pages:
        md = mirror(p, url)
        write_if_changed(p.with_name("index.html.md"), md)
        mirrors.append(md)

    llms = (DOCS / "llms.txt").read_text(encoding="utf-8")
    header = re.split(r"\n(?=## )", llms, maxsplit=1)[0].strip()
    full = "\n\n---\n\n".join([header] + [m.strip() for m in mirrors]) + "\n"
    write_if_changed(DOCS / "llms-full.txt", full)

    sm = ['<?xml version="1.0" encoding="UTF-8"?>',
          '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">']
    for p, url in pages:
        sm += ["  <url>", f"    <loc>{escape(url)}</loc>",
               f"    <lastmod>{lastmod(p)}</lastmod>", "  </url>"]
    sm.append("</urlset>")
    write_if_changed(DOCS / "sitemap.xml", "\n".join(sm) + "\n")

    problems = validate(pages)
    if problems:
        print("site-extras: validation FAILED", file=sys.stderr)
        for pr in problems:
            print("  - " + pr, file=sys.stderr)
        return 1
    print(f"site-extras: {len(pages)} pages, {len(pages)} mirrors, llms-full.txt, sitemap.xml")
    if inserted:
        print("site-extras: added alternate link to " + ", ".join(inserted))
    print("site-extras: validation OK (llms.txt links resolve, one canonical per page, sitemap parses)")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Fail as e:
        print(f"site-extras: {e}", file=sys.stderr)
        sys.exit(1)
