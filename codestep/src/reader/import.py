"""Regenerate the offline reader from the pinned Rust toolchain's mdBook HTML."""
from html.parser import HTMLParser
from pathlib import Path
import json
import re
import subprocess


class Reader(HTMLParser):
    def __init__(self):
        super().__init__()
        self.pre = False
        self.text = ""
        self.anchor = ""
        self.result = []

    def flush(self):
        if self.text.strip():
            self.result.append((self.anchor, self.text.strip()))
        self.text = ""

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag in ("h1", "h2", "h3", "h4", "h5"):
            self.flush()
            self.anchor = attrs.get("id", "")
            self.text = "### "
        elif tag == "pre":
            self.pre = True
            self.text += "\n\n```\n"
        elif tag == "code" and not self.pre:
            self.text += "`"
        elif tag == "img":
            self.text += attrs.get("alt", "")
        elif tag == "li":
            self.text += "\n- "
        elif tag == "br":
            self.text += "\n"
        elif tag in ("td", "th"):
            self.text += "  |  "

    def handle_endtag(self, tag):
        if tag == "pre":
            self.pre = False
            self.text += "\n```\n\n"
        elif tag == "code" and not self.pre:
            self.text += "`"
        elif tag in ("p", "h1", "h2", "h3", "h4", "h5", "ul", "ol", "table", "figcaption"):
            self.text += "\n\n"
        elif tag == "tr":
            self.text += "\n"

    def handle_data(self, text):
        if self.pre or text.strip() or text == " ":
            self.text += text if self.pre else text.replace("\n", " ")


root = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
pages = []
book = root / "share/doc/rust/html/book"
for path in sorted(book.glob("ch[0-9][0-9]-*.html")) + sorted(book.glob("appendix-*.html")):
    html = path.read_text()
    if "<main>" not in html:
        continue
    parser = Reader()
    parser.feed(html.split("<main>")[1].split("</main>")[0])
    parser.flush()
    for anchor, text in parser.result:
        pages.append((path.name, anchor, re.sub(r'\n{3,}', '\n\n', text)))
Path(__file__).with_name("sections.json").write_text(
    "[\n" + ",\n".join(json.dumps(p, ensure_ascii=False) for p in pages) + "\n]\n"
)
