"""Development PDF text extraction through a disposable worker process."""

import io
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import TypedDict

from pypdf import PdfReader, apply_configuration

MAX_BYTES = 20_000_000
MAX_PAGES = 200
MAX_TEXT = 100_000
MAX_STREAM = 2_000_000
PARSE_SECONDS = 10


class PageText(TypedDict):
    page: int
    text: str


class Evidence(TypedDict):
    page: int | None
    text: str


class PdfError(ValueError):
    pass


def extract_pdf(data: bytes) -> list[PageText]:
    """Return page-numbered text or a stable error code."""
    if len(data) > MAX_BYTES:
        raise PdfError("pdf_too_large")
    environment = {key: os.environ[key] for key in ("SystemRoot",) if key in os.environ}
    try:
        result = subprocess.run(
            [sys.executable, "-I", str(Path(__file__).resolve())],
            input=data,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            env=environment,
            timeout=PARSE_SECONDS,
        )
    except subprocess.TimeoutExpired:
        raise PdfError("pdf_timeout") from None
    except OSError:
        raise PdfError("pdf_worker_unavailable") from None
    if result.returncode != 0:
        raise PdfError("invalid_pdf")
    reply = json.loads(result.stdout)
    if "error" in reply:
        raise PdfError(reply["error"])
    return reply["pages"]


def _parse(data: bytes) -> list[PageText]:
    if len(data) > MAX_BYTES:
        raise PdfError("pdf_too_large")
    if not data.startswith(b"%PDF-"):
        raise PdfError("invalid_pdf")
    pages: list[PageText] = []
    remaining = MAX_TEXT
    with apply_configuration(
        maximum_declared_stream_length=MAX_STREAM,
        array_based_stream_maximum_output_length=MAX_STREAM,
        zlib_maximum_output_length=MAX_STREAM,
        lzw_maximum_output_length=MAX_STREAM,
        run_length_maximum_output_length=MAX_STREAM,
        brotli_maximum_output_length=MAX_STREAM,
        jbig2_maximum_output_length=MAX_STREAM,
        jbig2dec_binary=None,
        page_tree_maximum_page_entries=8_000,
        xform_maximum_invocations_per_extraction=32,
    ):
        with PdfReader(
            io.BytesIO(data),
            strict=True,
            xref_stream_maximum_entries=50_000,
            xref_rebuild_maximum_entries=50_000,
        ) as reader:
            if reader.is_encrypted:
                raise PdfError("pdf_encrypted")
            if len(reader.pages) > MAX_PAGES:
                raise PdfError("pdf_too_many_pages")
            for number, page in enumerate(reader.pages, 1):
                text = page.extract_text().strip()
                remaining -= len(text)
                if remaining < 0:
                    raise PdfError("pdf_text_too_large")
                if text:
                    pages.append({"page": number, "text": text})
    if not pages:
        raise PdfError("pdf_no_text")
    return pages


def _preview(data: bytes) -> None:
    try:
        pages = extract_pdf(data)
    except PdfError as error:
        sys.stdout.buffer.write(str(error).encode("ascii"))
        raise SystemExit(1) from None
    text = "\n\n".join(f"Page {page['page']}\n{page['text']}" for page in pages)
    sys.stdout.buffer.write(text[:4001].encode("utf-8", errors="replace"))


def find_evidence(query: str, pages: list[Evidence]) -> list[Evidence]:
    phrase = " ".join(query.split())
    if not phrase or len(phrase) > 160:
        raise PdfError("invalid_search")
    pattern = re.compile(re.escape(phrase), re.IGNORECASE)
    results: list[Evidence] = []
    for page in pages:
        text = re.sub(r"\s+", " ", page["text"]).strip()
        previous_end = 0
        for match in pattern.finditer(text):
            if match.start() < previous_end:
                continue
            start = max(0, match.start() - 90)
            end = min(len(text), match.end() + 90)
            excerpt = ("…" if start else "") + text[start:end] + ("…" if end < len(text) else "")
            results.append({"page": page["page"], "text": excerpt})
            previous_end = end
            if len(results) == 3:
                return results
    return results


QUESTION_WORDS = frozenset(
    "a an are can could did do does for how i in is me of on please tell that the to was "
    "were what when where which who will with would you".split()
)
WORD = re.compile(r"[^\W_]+")


def answer_evidence(question: str, pages: list[Evidence]) -> list[Evidence]:
    if not question.strip() or len(question) > 160:
        raise PdfError("invalid_search")
    terms = set(WORD.findall(question.casefold())) - QUESTION_WORDS
    if not terms:
        return []
    ranked: list[tuple[int, Evidence]] = []
    for page in pages:
        text = re.sub(r"\s+", " ", page["text"]).strip()
        for sentence in re.split(r"(?<=[.!?])\s+", text):
            # Long runs are searched in overlapping windows with bounded evidence size.
            for start in range(0, len(sentence), 240):
                excerpt = sentence[start : start + 360].strip()
                words = WORD.findall(excerpt.casefold())
                if not terms.issubset(words):
                    continue
                ranked.append((len(words), {"page": page["page"], "text": excerpt}))
                ranked.sort(key=lambda candidate: candidate[0])
                del ranked[3:]
                break
    return [evidence for _, evidence in ranked]


def _search(is_pdf: bool, question: bool) -> None:
    header = sys.stdin.buffer.readline(642)
    if not header.endswith(b"\n"):
        raise PdfError("invalid_search")
    query = header.decode("utf-8").strip()
    limit = MAX_BYTES if is_pdf else 5_000_000
    data = sys.stdin.buffer.read(limit + 1)
    if len(data) > limit:
        raise PdfError("file_too_large")
    pages: list[Evidence] = (
        [{"page": item["page"], "text": item["text"]} for item in extract_pdf(data)]
        if is_pdf
        else [{"page": None, "text": data.decode("utf-8-sig")}]
    )
    retrieve = answer_evidence if question else find_evidence
    print(json.dumps(retrieve(query, pages)))


if __name__ == "__main__":
    if sys.argv[1:] in (["--search-pdf"], ["--search-text"], ["--ask-pdf"], ["--ask-text"]):
        try:
            _search(sys.argv[1].endswith("-pdf"), sys.argv[1].startswith("--ask-"))
        except PdfError as error:
            sys.stdout.buffer.write(str(error).encode("ascii"))
            sys.exit(1)
        except UnicodeError:
            sys.stdout.buffer.write(b"invalid_text_file")
            sys.exit(1)
        sys.exit(0)
    data = sys.stdin.buffer.read(MAX_BYTES + 1)
    if sys.argv[1:] == ["--preview"]:
        _preview(data)
        sys.exit(0)
    try:
        print(json.dumps({"pages": _parse(data)}))
    except PdfError as error:
        print(json.dumps({"error": str(error)}))
    except Exception:
        print(json.dumps({"error": "invalid_pdf"}))
