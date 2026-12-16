# spike: Needle 3 on the action path

**Date:** 2026-09-20. **Question:** should a small local intent model (Cactus Needle 3,
8-29 MB, Apache-2.0) replace or precede the frontier model as the router for voice commands?

**Answer:** not on the action path, on this registry, today. The finding is recorded as
**X6** in `docs/memory.md`.

This directory records the historical measurement and findings. It is not a maintained tool:
nothing in the repo imports or runs it. The three legacy Python spike scripts were retired from
the repository while preserving their exact pre-removal SHA-256 provenance below.

## Historical scripts (retired)

| File | Pre-removal SHA-256 | What it measured |
| --- | --- | --- |
| `registry.py` (retired) | `cf6e1dd00c5c3b417ee4100cd33d73374c82b0df01ed17d71560d7976ba6c28f` | Our 22 capabilities, expressed as Needle tools the way its tool guide asks for: one tool per action, names users say, formats in descriptions, and three deliberately confusable pairs (`switch_to_app` / `open_app`, `take_note` / `search_notes`, `search_web` / `search_notes`) |
| `eval_main.py` (retired) | `692d45aa311b9553f4597dc3fbbd3ac718695d386756c717075d961b3b3b4358` | The measurement: a **fresh agent per utterance**, three separately scored sets (intent, dictation, out-of-scope), a confidence threshold sweep, and a 40-line keyword matcher as the baseline |
| `eval_edge.py` (retired) | `a66eb3edc1091b38912dc7284c79b45109eba3bd1db352d132b59ec8ab25c297` | Determinism (same input three times) and the trigger-prefix case, which is how our voice hook would actually call it |

## How it was run (historical)

The retired scripts were originally executed against `cactus-needle` 3.0.3 with
`NEEDLE_TELEMETRY=0` and `DO_NOT_TRACK=1` set before importing so the run stayed offline.
The files are no longer checked in; recover them from git history at commit `d74d94d3` on `main` if
an archival re-run is ever needed.

## What it found, in one line each

- Intent accuracy **17/20 (85%)** against a keyword matcher's **16/20 (80%)**, on our registry.
- Every dictation sentence produced a call, at confidence **0.97 to 1.00**.
- Raising the act threshold to **0.90** removes **none** of those and costs 3 intent points.
- **78 ms** p50, 110 MB RAM, 673 tok/s decode, deterministic across repeats.
- The trigger word leaks into arguments: `"emma, take a screenshot"` -> `take_note(text="emma")`.

## What is deliberately not here

Run 1 of this spike, which called `complete()` 35 times on **one** agent. State carried
between turns (an argument from the previous utterance reappeared), so its numbers are not
trustworthy. The corrected method is `eval_main.py`. The mistake is recorded because it is
the kind that produces a confident wrong verdict.

## When to revisit

When a fine-tune on our own registry, with dictation sentences as explicit negatives, clears
zero false positives on a 100-utterance dictation set. Their own published lift is 18 to 36
points on the target distribution, so the base-model numbers here are a floor, not a ceiling.
Two cautions from their documentation: a tuned archive reports `confidence` as `None` (the
calibration head is not updated by a fine-tune), and non-English calls measured at 0.0
confidence.
