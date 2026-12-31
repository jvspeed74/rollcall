# /// script
# requires-python = ">=3.11"
# dependencies = ["markitdown", "pypdf"]
# ///
"""Save published sources as plain text, and check that quotes from them are real.

    uv run sources.py fetch <directory> <name>=<url> [<name>=<url> ...]
    uv run sources.py check <record.md>

`fetch` saves each page as <directory>/<name>.md. If the URL ends in #<heading>, it saves only that section. It fails
if a page cannot be read or is nearly empty, or if the heading is missing. Compare the printed title with the source
that you wanted.

`check` reads the table in the record. Its columns are: source, saved file, exact quote, what it bears on. File
names are relative to the record. It fails if a quote is not in its file, or if a cell is empty.
"""

import gzip
import html
import io
import re
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from markitdown import MarkItDown, StreamInfo
from pypdf import PdfReader

MIN_PAGE_WORDS = 100
MIN_QUOTE_WORDS = 5
# Some sites refuse the default agent of a Python library, or a client that does not accept gzip.
HEADERS = {"User-Agent": "Mozilla/5.0 (compatible; sources.py)", "Accept-Encoding": "gzip"}


def without_links(markdown: str) -> str:
    """Replace each link and image with its text, so that a quote can run across one."""
    link = r"!?\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\((?:[^()]|\([^()]*\))*\)"
    return re.sub(link, r"\1", markdown)


def comparable(text: str) -> str:
    """Keep letters and digits only: line wraps, hyphenation, and quote marks differ between copies."""
    return "".join(c for c in text.casefold() if c.isalnum())


def section(markdown: str, heading: str) -> str:
    """Return the section whose heading has this anchor, with its subsections."""
    level = 0
    kept = []
    in_code = False
    for line in markdown.splitlines():
        if line.lstrip().startswith("```"):
            in_code = not in_code
        # A line that starts with # inside a code block is a comment.
        if not in_code and (match := re.match(r"(#+)\s+(.*)", line)):
            if level and len(match[1]) <= level:
                break
            if not level and re.sub(r"[^\w\s-]", "", match[2]).strip().lower().replace(" ", "-") == heading:
                level = len(match[1])
        if level:
            kept.append(line)
    if not kept:
        raise ValueError(f"no heading #{heading}")
    return "\n".join(kept)


def read_page(url: str) -> tuple[str, str]:
    """Return the title and the text of a page."""
    address, _, heading = url.partition("#")
    with urllib.request.urlopen(urllib.request.Request(address, headers=HEADERS), timeout=30) as response:
        body = response.read()
        if response.headers.get("Content-Encoding") == "gzip":
            body = gzip.decompress(body)
        charset = response.headers.get_content_charset("utf-8")
    if body.startswith(b"%PDF"):
        text = "\n".join(page.extract_text() for page in PdfReader(io.BytesIO(body)).pages)
        title = " ".join(text.split())[:100]
    else:
        info = StreamInfo(extension=".html", charset=charset)
        text = without_links(MarkItDown().convert_stream(io.BytesIO(body), stream_info=info).text_content)
        found = re.search(r"<title[^>]*>(.*?)</title>", body.decode(charset, "replace"), re.S | re.I)
        title = html.unescape(" ".join(found[1].split())) if found else "no title"
    return title, section(text, heading) if heading else text


def save(directory: Path, source: str) -> tuple[bool, str]:
    name, separator, url = source.partition("=")
    if not separator or not re.fullmatch(r"[\w-]+", name) or not url.startswith("https://"):
        return False, f"FAIL  {source}: write it as name=https://..."
    saved = directory / f"{name}.md"
    # A copy from an earlier run must not stand in for a page that cannot be read now.
    saved.unlink(missing_ok=True)
    try:
        title, text = read_page(url)
    except Exception as error:  # any failure means that the source was not read
        return False, f"FAIL  {name}: {error}"
    words = len(text.split())
    if not url.partition("#")[2] and words < MIN_PAGE_WORDS:
        return False, f"FAIL  {name}: only {words} words at {url}"
    saved.write_text(text, encoding="utf-8")
    return True, f"ok    {name}.md  {words} words, ~{len(text) // 4} tokens  title: {title}"


def fetch(directory: Path, sources: list[str]) -> bool:
    directory.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(max_workers=6) as pool:
        results = list(pool.map(lambda source: save(directory, source), sources))
    for _, line in results:
        print(line)
    return all(ok for ok, _ in results)


def rows(record: str) -> list[list[str]]:
    """Return the cells of each table row, without the header and the line below it."""
    lines = [line.strip() for line in record.splitlines() if line.strip().startswith("|")]
    if len(lines) < 2 or not re.fullmatch(r"[|:\s-]+", lines[1]):
        raise ValueError("the table needs a header row, and a line of dashes below it")
    return [[cell.strip() for cell in re.split(r"(?<!\\)\|", line)[1:-1]] for line in lines[2:]]


def check(record: Path) -> bool:
    try:
        table = rows(record.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        print(f"FAIL  {record}: {error}")
        return False
    if not table:
        print(f"FAIL  {record}: no table rows")
        return False
    ok = True
    for row in table:
        problem = None
        if len(row) != 4 or not all(row):
            problem = "needs four cells, none of them empty"
        else:
            _, file, quote, _ = row
            page = record.parent / file.strip("`")
            if len(quote.split()) < MIN_QUOTE_WORDS:
                problem = f"the quote has fewer than {MIN_QUOTE_WORDS} words"
            elif not page.is_file():
                problem = f"{page} does not exist"
            elif comparable(quote) not in comparable(page.read_text(encoding="utf-8")):
                problem = f"the quote is not in {page.name}: {quote}"
        print(f"FAIL  {row[0] if row else '?'}: {problem}" if problem else f"ok    {row[0]}")
        ok = ok and problem is None
    print(f"{len(table)} rows checked")
    return ok


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    match sys.argv[1:]:
        case ["fetch", directory, *sources] if sources:
            return 0 if fetch(Path(directory), sources) else 1
        case ["check", record]:
            return 0 if check(Path(record)) else 1
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
