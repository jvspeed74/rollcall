"""Removes doc comments from Rust files so that new ones are written from the code.

  start FILE...        save a copy of each file, then remove its doc comments
  old FILE...          print the path of each saved copy
  show FILE...         print the comments written since `start`, each with its item, then the
                       notes, then a review code
  finish CODE FILE...  check that only comments changed and that the `show` that printed CODE
                       printed every file as it is, then delete the copies
  restore FILE...      put the saved copies back

Doc comments in `#[cfg(test)]` modules stay, and so do those on functions whose body
is `todo!()` or `unimplemented!()`. Copies and notes are kept in one folder in the
Git directory. The last `finish` or `restore` deletes that folder with everything in it.
"""

import hashlib
import io
import re
import secrets
import shutil
import subprocess
import sys
from pathlib import Path

DOC = re.compile(r"\s*//(?:/(?!/)|!)")
TEST_MODULE = re.compile(r"\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")
FUNCTION = re.compile(r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern(?:\s+\"[^\"]*\")?)\s+)*fn\s")
UNFINISHED = re.compile(r"\b(?:todo|unimplemented)!\s*[(\[{]")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout.strip()


def store() -> Path:
    return Path(git("rev-parse", "--git-path", "rust-comments")).resolve()


def notes() -> Path:
    return store() / "notes.md"


def copy_of(file: Path) -> Path:
    root = Path(git("rev-parse", "--show-toplevel")).resolve()
    return store() / file.resolve().relative_to(root)


def shown(copy: Path) -> Path:
    """Where `show` records what it printed."""
    return copy.with_name(copy.name + ".shown")


def digest(file: Path) -> str:
    return hashlib.sha256("\n".join(line.rstrip("\r\n") for line in read(file)).encode("utf-8")).hexdigest()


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
        elif out and not out[-1].strip() and end < len(lines) and not lines[end].strip():
            end += 1  # Two blank lines would meet here, which rustfmt rejects.
        i = end
    return out


def without_leading_blanks(lines: list[str]) -> list[str]:
    """Drops the blank lines that a removed module comment leaves at the top, which rustfmt rejects."""
    first = next((i for i, line in enumerate(lines) if line.strip()), 0)
    return lines[first:]


def code_only(lines: list[str]) -> list[str]:
    """The lines that are not comments, without line endings, which tools can rewrite."""
    raw = in_raw_string(lines)
    return [l.rstrip("\r\n") for l, text in zip(lines, raw) if text or (l.strip() and not l.lstrip().startswith("//"))]


def formatted(code: list[str]) -> str | None:
    """The code as rustfmt prints it, or `None` if rustfmt cannot."""
    try:
        run = subprocess.run(
            ["rustfmt", "--edition", "2024", "--emit", "stdout"],
            input="\n".join(code), capture_output=True, text=True, encoding="utf-8",
        )
    except OSError:
        return None
    return run.stdout if run.returncode == 0 else None


def same_code(new: list[str], old: list[str]) -> bool:
    """Accepts layout that rustfmt changes because a comment is gone."""
    a, b = code_only(new), code_only(old)
    if a == b:
        return True
    layout = formatted(a)
    return layout is not None and layout == formatted(b)


def written(file: Path, copy: Path) -> list[str]:
    """Each doc comment outside test modules, and each ordinary comment that is new, with its item."""
    lines, old = read(file), read(copy)
    kept = {line.strip() for line in strip(old) if DOC.match(line)}
    ordinary = {line.strip() for line in old}
    raw, out, i = in_raw_string(lines), [], 0
    while i < len(lines):
        if lines[i].strip() == "#[cfg(test)]" and any(TEST_MODULE.match(l) for l in lines[i + 1 : i + 4]):
            break
        if raw[i] or not lines[i].lstrip().startswith("//"):
            i += 1
            continue
        end = i
        while end < len(lines) and lines[end].lstrip().startswith("//"):
            end += 1
        block = [line.strip() for line in lines[i:end]]
        doc = DOC.match(lines[i]) is not None
        if any(line not in (kept if doc else ordinary) for line in block):
            item = end
            while item < len(lines) and (not lines[item].strip() or lines[item].lstrip().startswith("#")):
                item += 1
            inner = block[0].startswith("//!")
            name = "the module" if inner else lines[item].strip() if item < len(lines) else "end of file"
            out.append(f"{file}:{i + 1}  {name}\n" + "\n".join(f"    {line}" for line in block))
        i = end
    return out


def main() -> int:
    command, args = (sys.argv[1] if len(sys.argv) > 1 else ""), sys.argv[2:]
    code = args.pop(0) if command == "finish" and args else ""
    if command not in ("start", "old", "show", "finish", "restore") or not args:
        print(__doc__)
        return 2
    files, failed = [Path(a) for a in args], False
    if command == "finish" and Path(code).exists():
        print("`finish` needs the review code that `show` printed before the files.")
        return 2
    if command == "show":
        code = secrets.token_hex(4)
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
            after = without_leading_blanks(strip(before))
            file.write_bytes("".join(after).encode("utf-8"))
            print(f"{file}: removed {len(before) - len(after)} lines")
        elif not copy.exists():
            print(f"{file}: no saved copy")
            failed = True
        elif command == "old":
            print(copy)
        elif command == "show":
            print("\n\n".join(written(file, copy)) or f"{file}: no new comments", end="\n\n")
            shown(copy).write_text(f"{code} {digest(file)}", encoding="utf-8")
        elif command == "restore":
            file.write_bytes(copy.read_bytes())
            copy.unlink()
            shown(copy).unlink(missing_ok=True)
            print(f"{file}: restored")
        elif not same_code(read(file), read(copy)):
            print(f"{file}: something other than a comment changed. The copy is {copy}")
            failed = True
        elif not shown(copy).exists() or shown(copy).read_text(encoding="utf-8") != f"{code} {digest(file)}":
            print(f"{file}: not reviewed as it is. Run `show` on every file, review the whole output, and use its code.")
            failed = True
    if command == "start" and not failed:
        print(f"Write your notes in {notes()}")
    if command == "show":
        print("Notes\n")
        print(notes().read_text(encoding="utf-8") if notes().exists() else f"none. Write them in {notes()}")
        print(f"\nReview code: {code}")
    if command == "finish" and not failed:
        for file in files:
            copy_of(file).unlink()
            shown(copy_of(file)).unlink()
            print(f"{file}: only comments changed")
    if command in ("finish", "restore") and store().is_dir() and not any(store().rglob("*.rs")):
        shutil.rmtree(store())
    return int(failed)


if __name__ == "__main__":
    if isinstance(sys.stdout, io.TextIOWrapper):
        sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main())
