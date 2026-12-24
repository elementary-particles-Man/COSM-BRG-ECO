"""Host-side deterministic semantic search (no LLM, no generation).

This is NOT part of the MLA core and adds no MCP tool. The host supplies
only authorized sources (source_id + text). Results are candidate
snippets taken verbatim from the supplied text, with provenance.
Tombstoned / out-of-scope sources must be excluded by the host before
calling, and the index also enforces a tombstone set and scope filter
defensively. Scores are TF-IDF cosine similarities, not truth claims.
"""
import math
import re
from collections import Counter
from dataclasses import dataclass

_TOKEN_RE = re.compile(r"[^\W_]+", re.UNICODE)


def tokenize(text: str) -> list[str]:
    if not isinstance(text, str):
        raise TypeError("text must be str")
    return [t.casefold() for t in _TOKEN_RE.findall(text)]


@dataclass(frozen=True)
class Document:
    source_id: str
    scope_id: str
    text: str

    def __post_init__(self):
        if not self.source_id or not self.source_id.strip():
            raise ValueError("source_id must not be empty")
        if not self.scope_id or not self.scope_id.strip():
            raise ValueError("scope_id must not be empty")
        if not isinstance(self.text, str):
            raise TypeError("text must be str")


@dataclass(frozen=True)
class SearchResult:
    source_id: str
    scope_id: str
    score: float
    snippet: str
    term_hits: tuple[str, ...]


class SemanticIndex:
    def __init__(self, tombstoned: set[str] | None = None):
        self._docs: dict[str, Document] = {}
        self._tombstoned: set[str] = set(tombstoned or set())
        self._df: Counter[str] = Counter()
        self._vectors: dict[str, dict[str, float]] = {}

    def add(self, doc: Document) -> None:
        if doc.source_id in self._tombstoned:
            raise ValueError(f"refusing to index tombstoned source: {doc.source_id}")
        if doc.source_id in self._docs:
            raise ValueError(f"duplicate source_id: {doc.source_id}")
        self._docs[doc.source_id] = doc
        self._rebuild()

    def tombstone(self, source_id: str) -> None:
        self._tombstoned.add(source_id)
        self._docs.pop(source_id, None)
        self._rebuild()

    def _rebuild(self) -> None:
        self._df = Counter()
        counts: dict[str, Counter] = {}
        for sid, doc in self._docs.items():
            c = Counter(tokenize(doc.text))
            counts[sid] = c
            for term in c:
                self._df[term] += 1
        n = max(len(self._docs), 1)
        self._vectors = {}
        for sid, c in counts.items():
            vec = {}
            for term, freq in c.items():
                idf = math.log((n + 1) / (self._df[term] + 1)) + 1.0
                vec[term] = (1.0 + math.log(freq)) * idf if freq > 0 else idf
            norm = math.sqrt(sum(v * v for v in vec.values())) or 1.0
            self._vectors[sid] = {t: v / norm for t, v in vec.items()}

    def _query_vector(self, query: str) -> dict[str, float]:
        tokens = tokenize(query)
        if not tokens:
            raise ValueError("query must contain at least one token")
        n = max(len(self._docs), 1)
        vec = {}
        for term in set(tokens):
            if term in self._df:
                vec[term] = math.log((n + 1) / (self._df[term] + 1)) + 1.0
        norm = math.sqrt(sum(v * v for v in vec.values())) or 1.0
        return {t: v / norm for t, v in vec.items()}

    def search(self, query: str, *, scope_id: str | None = None,
               top_k: int = 5, min_score: float = 0.0) -> list[SearchResult]:
        if top_k <= 0:
            raise ValueError("top_k must be positive")
        if not (0.0 <= min_score <= 1.0):
            raise ValueError("min_score must be in [0, 1]")
        qv = self._query_vector(query)
        if not qv:
            return []
        scored: list[SearchResult] = []
        for sid, doc in self._docs.items():
            if sid in self._tombstoned:
                continue
            if scope_id is not None and doc.scope_id != scope_id:
                continue
            dv = self._vectors[sid]
            score = sum(qv[t] * dv.get(t, 0.0) for t in qv)
            if score < min_score:
                continue
            hits = tuple(sorted(t for t in qv if t in dv))
            if not hits:
                continue
            scored.append(SearchResult(sid, doc.scope_id, score, doc.text, hits))
        # Deterministic: score desc, then source_id asc.
        scored.sort(key=lambda r: (-r.score, r.source_id))
        return scored[:top_k]

    def __len__(self) -> int:
        return len(self._docs)
