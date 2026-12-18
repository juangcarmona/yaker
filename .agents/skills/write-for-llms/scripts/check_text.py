#!/usr/bin/env python3
"""Advisory text checks. No network, rewriting, or semantic-equivalence claim."""

import argparse
from collections import Counter
import json
from pathlib import Path
import re


NUMBER = re.compile(r"(?<!\w)[+-]?\d+(?:[.,]\d+)*(?:%|\b)")
LITERAL = re.compile(r"(`+)([^`]+?)\1", re.DOTALL)
VAGUE = {
    "en": re.compile(r"\b(?:properly|efficiently|adequately|soon|quickly|as appropriate|as needed|"
                     r"etc|adequate|reasonable|improve|optimize|handle|ensure)\b", re.I),
    "es": re.compile(r"\b(?:pronto|rápidamente|adecuadamente|correctamente|según sea necesario|"
                     r"mejorar|optimizar)\b", re.I),
}
COMPLEX = re.compile(r"\b(?:utilize|commence|in order to|prior to|subsequent to|in the event that|"
                     r"perform a verification of|make a modification to|carry out an investigation of)\b", re.I)
SENTENCE_TARGETS = {"procedural": 20, "descriptive": 25}


def prose_paragraphs(text):
    """Approximate prose sentences; omit fenced code and treat inline code as one word."""
    text = re.sub(r"(?ms)^[ \t]*(`{3,}|~{3,})[^\n]*\n.*?^[ \t]*\1[ \t]*(?=\n|$)", "", text)
    text = LITERAL.sub("LITERAL", text)
    text = re.sub(r"(?m)^#{1,6}\s+.*$", "", text)
    # shortcut: punctuation/whitespace segmentation for English and Spanish prose;
    # abbreviations and other writing systems need language-aware review.
    for block in re.split(r"\n\s*\n|\n(?=[ \t]*(?:[-*+]|\d+[.)])\s)", text):
        block = re.sub(r"^[ \t]*(?:[-*+]|\d+[.)])\s+", "", block).strip()
        if block:
            yield [sentence.strip() for sentence in re.split(r"(?<=[.!?])\s+", block) if sentence.strip()]


def text_metrics(text):
    paragraphs = list(prose_paragraphs(text))
    lengths = [len(sentence.split()) for paragraph in paragraphs for sentence in paragraph]
    return {"words": sum(lengths), "sentences": len(lengths), "paragraphs": len(paragraphs),
            "max_sentence_words": max(lengths, default=0),
            "max_paragraph_sentences": max(map(len, paragraphs), default=0)}


def inventory(text):
    return {
        "numbers": Counter(NUMBER.findall(text)),
        "code_literals": Counter(m.group(2).strip() for m in LITERAL.finditer(text)),
    }


def check(source, candidate=None, max_words=None, *, text_type="descriptive", language="en"):
    """Return review cues, including multiset changes to protected tokens."""
    if text_type not in SENTENCE_TARGETS or language not in {"en", "es", "other"}:
        raise ValueError("unsupported text type or language")
    if max_words is not None and (type(max_words) is not int or max_words < 1):
        raise ValueError("max_words must be a positive integer")
    limit = max_words if max_words is not None else SENTENCE_TARGETS[text_type]
    target = source if candidate is None else candidate
    findings = []
    # Literal and fenced-code contents are not ordinary vocabulary to simplify.
    prose = re.sub(r"(?ms)^[ \t]*(`{3,}|~{3,})[^\n]*\n.*?^[ \t]*\1[ \t]*(?=\n|$)", "", target)
    prose = LITERAL.sub("LITERAL", prose)
    patterns = [("vague-language", VAGUE[language])] if language in VAGUE else []
    if language == "en":
        patterns.append(("complex-expression", COMPLEX))
    for rule, pattern in patterns:
        for match in pattern.finditer(prose):
            findings.append({"rule": rule, "text": match.group()})
    for paragraph_index, paragraph in enumerate(prose_paragraphs(target), 1):
        if language != "other" and len(paragraph) > 6:
            findings.append({"rule": "long-paragraph", "paragraph": paragraph_index,
                             "sentences": len(paragraph), "limit": 6})
        for sentence_index, sentence in enumerate(paragraph, 1):
            words = len(sentence.split())
            if (language != "other" or max_words is not None) and words > limit:
                findings.append({"rule": "long-sentence", "paragraph": paragraph_index,
                                 "sentence": sentence_index, "words": words, "limit": limit})
    if candidate is not None:
        before, after = inventory(source), inventory(candidate)
        for kind in before:
            removed = list((before[kind] - after[kind]).elements())
            added = list((after[kind] - before[kind]).elements())
            if removed or added:
                findings.append({"rule": "changed-" + kind.replace("_", "-"),
                                 "removed": removed, "added": added})
    return findings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--candidate", type=Path)
    parser.add_argument("--text-type", choices=sorted(SENTENCE_TARGETS), default="descriptive",
                        help="Select explicitly; procedural target 20 words, descriptive target 25")
    parser.add_argument("--language", choices=["en", "es", "other"], default="en",
                        help="Vocabulary cues are language-specific; no grammar or noun-cluster parser")
    parser.add_argument("--max-words", type=int, help="Override sentence review target; not a compliance limit")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--fail-on-findings", action="store_true")
    args = parser.parse_args()
    if args.max_words is not None and args.max_words < 1:
        parser.error("--max-words must be positive")
    try:
        source = args.source.read_text(encoding="utf-8")
        candidate = args.candidate.read_text(encoding="utf-8") if args.candidate else None
        findings = check(source, candidate, args.max_words, text_type=args.text_type, language=args.language)
    except (OSError, UnicodeError, ValueError) as error:
        parser.exit(2, f"Input error: {error}\n")
    if args.json:
        report = {"advisory_only": True, "language": args.language, "text_type": args.text_type,
                  "source_metrics": text_metrics(source), "findings": findings}
        if candidate is not None:
            report["candidate_metrics"] = text_metrics(candidate)
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        print("Advisory findings (not an equivalence or compliance verdict):")
        for finding in findings:
            print(json.dumps(finding, ensure_ascii=False))
        if not findings:
            print("No configured cues found. Semantic review is still required.")
    return 1 if findings and args.fail_on_findings else 0


if __name__ == "__main__":
    raise SystemExit(main())
