"""Removes doc comments from Rust files so that new ones are written from the code.

  start FILE...    save a copy of each file, then remove its doc comments
  old FILE         print the path of the saved copy
  finish FILE...   check that only comments changed, then delete the copies
  restore FILE...  put the saved copies back

Doc comments in `#[cfg(test)]` modules stay, and so do those on functions whose body
is `todo!()` or `unimplemented!()`. Copies are kept in the Git directory.
"""

import re
import subprocess
import sys
from pathlib import Path

DOC = re.compile(r"\s*//(?:/(?!/)|!)")
TEST_MODULE = re.compile(r"\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")
FUNCTION = re.compile(r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern(?:\s+\"[^\"]*\")?)\s+)*fn\s")
UNFINISHED = re.compile(r"\b(?:todo|unimplemented)!\s*[(\[{]")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout.strip()


def copy_of(file: Path) -> Path:
    root = Path(git("rev-parse", "--show-toplevel")).resolve()
    store = Path(git("rev-parse", "--git-path", "rust-comments")).resolve()
    return store / file.resolve().relative_to(root)


def read(file: Path) -> list[str]:
    return file.read_bytes().decode("utf-8").splitlines(keepends=True)


def in_raw_string(lines: list[str]) -> list[bool]:
    """Marks the lines that start inside a raw string, where `///` is text."""
    inside, closing = [], None
    for line in lines:
        inside.append(closing is not None)
        at = 0
        while True:
            if closing is None:
                if DOC.match(line) or line.lstrip().startswith("//"):
                    break
                opened = re.compile(r"\bb?r(#*)\"").search(line, at)
                if not opened:
                    break
                closing, at = '"' + opened[1], opened.end()
            else:
                end = line.find(closing, at)
                if end < 0:
                    break
                at, closing = end + len(closing), None
    return inside


def body_is_unfinished(lines: list[str], start: int) -> bool:
    depth, opened = 0, False
    for line in lines[start:]:
        code = line.split("//")[0]
        if opened and UNFINISHED.search(code) or UNFINISHED.search(code.partition("{")[2]):
            return True
        depth += code.count("{") - code.count("}")
        opened = opened or "{" in code
        if (opened and depth <= 0) or (not opened and code.rstrip().endswith(";")):
            return False
    return False


def strip(lines: list[str]) -> list[str]:
    raw, out, i = in_raw_string(lines), [], 0
    while i < len(lines):
        if lines[i].strip() == "#[cfg(test)]" and any(TEST_MODULE.match(l) for l in lines[i + 1 : i + 4]):
            return out + lines[i:]
        if raw[i] or not DOC.match(lines[i]):
            out.append(lines[i])
            i += 1
            continue
        end = i
        while end < len(lines) and DOC.match(lines[end]):
            end += 1
        item = end
        while item < len(lines) and (lines[item].lstrip().startswith("#") or DOC.match(lines[item])):
            item += 1
        if item < len(lines) and FUNCTION.match(lines[item]) and body_is_unfinished(lines, item):
            out += lines[i:end]
        i = end
    return out


def code_only(lines: list[str]) -> list[str]:
    """The lines that are not comments, without line endings, which tools can rewrite."""
    raw = in_raw_string(lines)
    return [l.rstrip("\r\n") for l, text in zip(lines, raw) if text or (l.strip() and not l.lstrip().startswith("//"))]


def main() -> int:
    if len(sys.argv) < 3 or sys.argv[1] not in ("start", "old", "finish", "restore"):
        print(__doc__)
        return 2
    command, files, failed = sys.argv[1], [Path(a) for a in sys.argv[2:]], False
    for file in files:
        copy = copy_of(file)
        if command == "start":
            if copy.exists():
                print(f"{file}: already started. Run `finish` or `restore` first.")
                failed = True
                continue
            copy.parent.mkdir(parents=True, exist_ok=True)
            copy.write_bytes(file.read_bytes())
            before = read(file)
            after = strip(before)
            file.write_bytes("".join(after).encode("utf-8"))
            print(f"{file}: removed {len(before) - len(after)} doc comment lines")
        elif not copy.exists():
            print(f"{file}: no saved copy")
            failed = True
        elif command == "old":
            print(copy)
        elif command == "restore":
            file.write_bytes(copy.read_bytes())
            copy.unlink()
            print(f"{file}: restored")
        elif code_only(read(file)) != code_only(read(copy)):
            print(f"{file}: something other than a comment changed. The copy is {copy}")
            failed = True
        else:
            copy.unlink()
            print(f"{file}: only comments changed")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
