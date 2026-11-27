#!/usr/bin/env python3
"""Regenerate src/questions.json and src/questions.ru.json from src/assessment.rs.

The Rust bank is the single source of truth; the JSON files are only a
serialisation for the web UI. `questions_json_matches_the_rust_bank` in
assessment.rs fails if they drift.

English prompts come straight from the Rust table, Russian ones from
scripts/questions.ru.txt (index-aligned, one prompt per line).
"""
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
AXES = [
    "Market",
    "Liberty",
    "Progressivism",
    "Transhumanism",
    "Democracy",
    "Obscurity",
    "Revolutionism",
]

GROUP_RE = re.compile(
    r"QuestionGroup \{\s*axis: Axis::(\w+),\s*pole: Pole::(\w+),\s*prompts: &\[(.*?)\],",
    re.S,
)
PROMPT_RE = re.compile(r'"((?:[^"\\]|\\.)*)"')


def main() -> None:
    rust = (ROOT / "src/assessment.rs").read_text()
    items = []
    for axis, pole, body in GROUP_RE.findall(rust):
        assert axis in AXES, axis
        for text in PROMPT_RE.findall(body):
            items.append(
                {
                    "axis": AXES.index(axis),
                    "pole": 1 if pole == "Positive" else -1,
                    "text": text,
                }
            )

    ru_lines = [
        line.strip()
        for line in (ROOT / "scripts/questions.ru.txt").read_text().splitlines()
        if line.strip()
    ]

    assert len(items) == 84, f"expected 84 prompts in assessment.rs, parsed {len(items)}"
    assert len(ru_lines) == 84, f"expected 84 Russian lines, got {len(ru_lines)}"
    for item, ru in zip(items, ru_lines):
        assert '"' not in item["text"], item["text"]

    (ROOT / "src/questions.json").write_text(
        json.dumps(items, ensure_ascii=False, indent=2) + "\n"
    )
    (ROOT / "src/questions.ru.json").write_text(
        json.dumps(ru_lines, ensure_ascii=False, indent=2) + "\n"
    )
    print(f"wrote {len(items)} questions and {len(ru_lines)} translations")


if __name__ == "__main__":
    main()
