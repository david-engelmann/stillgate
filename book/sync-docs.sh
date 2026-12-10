#!/bin/sh
set -eu

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BOOK_SRC="$ROOT_DIR/book/src"

mkdir -p "$BOOK_SRC/media"
cp "$ROOT_DIR/docs/media/"* "$BOOK_SRC/media/"

python3 - "$ROOT_DIR" "$BOOK_SRC" "README.md" "stillgate" <<'PY'
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
book_src = pathlib.Path(sys.argv[2])
intro_rel = sys.argv[3]
repo_name = sys.argv[4]

raw_media_prefix = f"https://raw.githubusercontent.com/david-engelmann/{repo_name}/main/docs/media/"
blob_docs_prefix = f"https://github.com/david-engelmann/{repo_name}/blob/main/docs/"
blob_root_prefix = f"https://github.com/david-engelmann/{repo_name}/blob/main/"
tree_examples_prefix = f"https://github.com/david-engelmann/{repo_name}/tree/main/examples"

def rewrite_media(text: str) -> str:
    text = text.replace(raw_media_prefix, "media/")
    text = re.sub(r"(?<![A-Za-z0-9_/-])docs/media/", "media/", text)
    return text

def rewrite_root_links(text: str) -> str:
    for rdoc in ("ROADMAP.md", "SECURITY.md", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "CHANGELOG.md"):
        text = text.replace(blob_root_prefix + rdoc, rdoc)
        text = text.replace(f"../{rdoc}", rdoc)
    for ext_root in ("CONTRACT.md", "AGENTS.md", "LICENSE"):
        text = text.replace(f"({ext_root})", f"({blob_root_prefix}{ext_root})")
        text = text.replace(f"(../{ext_root})", f"({blob_root_prefix}{ext_root})")
    text = text.replace(blob_docs_prefix, "")
    text = text.replace("(docs/", "(")
    return text

intro = (root / intro_rel).read_text(encoding="utf-8")
if "\n## Status\n" in intro:
    intro = intro.split("\n## Status\n", 1)[0].rstrip() + "\n"
intro = rewrite_root_links(rewrite_media(intro))
(book_src / "introduction.md").write_text(intro, encoding="utf-8")

for doc_name in (
    "EXAMPLES.md",
    "PLAYGROUND.md",
    "GUIDE.md",
    "CLI.md",
    "CI.md",
    "ARCHITECTURE.md",
    "FORMATS.md",
    "BENCHMARKS.md",
    "COMPARISON.md",
    "FAQ.md",
):
    txt = (root / "docs" / doc_name).read_text(encoding="utf-8")
    txt = rewrite_root_links(rewrite_media(txt))
    txt = txt.replace("../examples/", f"{tree_examples_prefix}/")
    (book_src / doc_name).write_text(txt, encoding="utf-8")

for root_doc in ("ROADMAP.md", "CHANGELOG.md", "SECURITY.md", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md"):
    txt = (root / root_doc).read_text(encoding="utf-8")
    txt = rewrite_root_links(rewrite_media(txt))
    (book_src / root_doc).write_text(txt, encoding="utf-8")
PY
