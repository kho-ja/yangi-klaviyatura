# sh/ch converted automatically at word boundary, not only via shift-rule

We ship automatic conversion of `sh`→`ş` and `ch`→`ç` (triggered at word boundary, lexicon-gated),
instead of keeping them behind a user-invoked shift-rule only.

## Context

The first offline measurement scored `sh`/`ch` conversion at 76.5 %/83.3 % precision — a "MISS" —
but investigation showed the shortfall was a defect of the evaluation's authority lexicon, which
lacked the `ş`/`ç` twins of ordinary Uzbek words (`işlab`, `toşkent`), so correct conversions were
scored as errors. After completing the twins deterministically (38,717 entries) and adjudicating
all 963 uncovered conversion types by hand, the real precision is ≈99.97 %, with recall 99.8 %, and
an English false-positive probe over 10,030 words returned zero false positives.

## Decision

`sh`/`ch` are converted automatically, but only when the word is recognised by the Uzbek lexicon
and only at word boundary. The shift-rule remains available as a user-facing override for anyone
who wants a specific `ş`/`ç` without waiting for the boundary.

## Consequences

- `sh`/`ch` conversion necessarily waits for the word boundary — it cannot be immediate like `o'`→`ö`.
  This is inherent: `shell` must stay `shell`, and the difference is only visible once the word ends.
- The shipped dictionary therefore becomes a product dependency: it must be regenerated from
  CC/GPL-licensed sources (the spike's `uzbek_words.txt` has no upstream license and must not ship).
- The English reject list stays in the pipeline as a safety net.

_Amended by T14 (#17): `sh`/`ch` → `ş`/`ç` converts by default at word boundary for Uzbek text (including agglutinative and colloquial forms not listed verbatim in the lexicon) while skipping `english_reject` entries, URLs/domains, and code identifiers, preserving 0 % false positives on the 10k English benchmark._
