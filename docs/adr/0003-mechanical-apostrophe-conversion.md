# Conversion rule is mechanical: every `o'` → `ö`, `g'` → `ğ`

The core converts **every** `o'`/`g'` to `ö`/`ğ` without exception, including hiatus cases where the
apostrophe is not a glottal marker (`yo'l` → `yöl`, `bo'ladi` → `böladi`).

## Context

Law OʻRQ-1184 (adopted 21.10.2026, in force 22.04.2027) replaces one paragraph of the 1993 Law: the
new alphabet is **28 letters + the tutuq sign** — `A B D E F G Ğ H I J K L M N O Ö P Q R S Ş Ç T U V X Y Z`
(note: **no `C`, no `W`**). The law itself contains **no conversion rule**; the character mapping is
still to be produced as a "single technical standard" (Cabinet action programme within two months of
adoption, i.e. by ~21.12.2026).

The Digital Technologies Ministry's Senate testimony (10.09.2026) states the intended mapping
mechanically and exception-free: *"the letters o', g', sh, ch in databases will be **automatically**
replaced with ö, ğ, ş, ç."* All three existing implementations (including the leading competitor)
behave the same way.

Open question (documented in `docs/research/new-alphabet-rules.md`): whether the apostrophe survives
in hiatus words (`yo'l`, `yo'q`, `ob'`) or is also rewritten (`yöl`). The law does not say; the
alphabet keeps the apostrophe as a sign, which argues it survives for hiatus — but the announced
technical standard is mechanical.

## Decision

Implement the mechanical rule as the default, exactly as announced and as every existing
implementation does. The immediate conversion is therefore **unconditionally safe** — it needs no
lexicon, no model, and cannot produce a wrong result; the cost is that it also rewrites hiatus
apostrophes, which is what the announced standard says to do.

## Consequences

- The immediate (no-latency) conversion layer stays simple and deterministic; the model layer is
  needed only for the two things the mechanical rule cannot do: restoring a **missing** apostrophe
  (`ozbek` → `özbek`) and deciding `sh`/`ch` (`shell` must stay `shell`).
- If the official technical standard (due ~21.12.2026) keeps the apostrophe for hiatus words, the
  conversion must gain a lexical exception layer. The engine must therefore keep the conversion
  rule behind a switch, and the lexicon will need to distinguish glottal from hiatus apostrophes.
- The "c" letter does not exist in the new alphabet; a standalone Latin `c` (loanwords only) has no
  defined target yet — tracked as an open item.
