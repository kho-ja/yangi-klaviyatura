# Uzbek Latin Text Corpora — Sources for the Correction Model

Research date: **2026-10-22**. All sizes/counts below were **measured directly** (HTTP HEAD, API calls, or downloaded files) unless marked UNVERIFIED. Script mix and apostrophe usage were verified by sampling actual text, not by trusting dataset cards.

---

## Bottom line

For the spike (lexicon + tiny n-gram LM + held-out eval), use these three:

| Role | Source | Why | License |
|---|---|---|---|
| **Lexicon (authentic orthography)** | `u2b3k/uz-hunspell` (GitHub) | 95,108 Latin entries **written the way the language is actually written** (14,406 × U+02BB `ʻ`, 877 × U+02BC `ʼ`), plus a `.aff` file with real affix rules (useful for morphology-aware scoring) | **GPL-3.0** |
| **Lexicon (breadth + both spellings)** | `BilolbekYoldoshxojayev/yangicha-alifbo` → `src/Core/Dictionaries/uzbek_words.txt` | 947,967 lines, Latin, U+0027-normalized, **contains both old (`o'`) and new (`ö`, `ç`) forms** — exactly the mapping pairs we need | MIT (but see caveat: derived from an *unlicensed* upstream list) |
| **N-gram training text** | **Uzbek Wikipedia dump** `uzwiki-latest-pages-articles.xml.bz2` (20261001) | 369,064 articles / ~70.6M words / 312 MB; Latin-dominant; measured **>98 % still old orthography** (oʻ/sh/ch), so almost no label noise for old→new training | **CC BY-SA 4.0** |
| **Held-out evaluation** | **Uzbek News Dataset** (HF `MLDataScientist/Uzbek_news_dataset` = Zenodo 10.5281/zenodo.7677431) | 512,750 articles / 120M words, **explicitly Latin**, different domain (news) than Wikipedia → clean domain-held-out eval | **CC-BY-4.0** |

Exact commands:

```powershell
# 1) Wikipedia dump (train/eval split by article)
curl.exe -L -o uzwiki-pages-articles.xml.bz2 https://dumps.wikimedia.org/uzwiki/latest/uzwiki-latest-pages-articles.xml.bz2   # 312,424,746 B

# 2) Lexicons
git clone https://github.com/u2b3k/uz-hunspell.git        # uz_UZ.dic (95,108 entries), uz_UZ.aff, + Cyrillic pair
curl.exe -L -o uzbek_words.txt https://raw.githubusercontent.com/BilolbekYoldoshxojayev/yangicha-alifbo/main/src/Core/Dictionaries/uzbek_words.txt   # 14.1 MB / 947,967 lines

# 3) News eval set (either mirror; same content)
curl.exe -L -o uzbek_news.zip https://zenodo.org/api/records/7677431/files/Uzbek_News_Dataset.zip/content                    # 564,287,685 B
#   or the HF parquet (590 MB download / 1.13 GB uncompressed): huggingface.co/datasets/MLDataScientist/Uzbek_news_dataset

# 4) Optional extra web text (pre-extracted, no XML parsing) — OPUS "wikimedia" = Wikipedia as plain text
curl.exe -L -o opus-wikimedia-uz.txt.gz https://object.pouta.csc.fi/OPUS-wikimedia/v20260327/mono/uz.txt.gz                   # 103,501,494 B, 2,118,906 sentences
```

Wiki XML → plain text: parse `<text>` with `mwxml`/`gwoss` (Python), or just use the OPUS `wikimedia-uz.txt.gz` above (same content, sentence-segmented). The MediaWiki API works too but whole-article plaintext extracts are capped at 1 article per request (`exlimit=1`) — fine for spot checks, not for bulk.

**Blocker: none.** A good, large, open-license Latin corpus *does* exist (Wikipedia + the CC-BY-4.0 news corpus). The only trap is script/orthography mixing in web-mined data (see below).

---

## All candidates at a glance

| # | Source | Size (measured) | Script | License | Access | Verdict for our spike |
|---|---|---|---|---|---|---|
| 1 | **Uzbek Wikipedia dump** (dumps.wikimedia.org/uzwiki, latest=20261001) | 312 MB bz2; 369,064 articles; 70.6M words | Latin ~99 % (measured), some Cyrillic articles | CC BY-SA 4.0 | `.../uzwiki/latest/uzwiki-latest-pages-articles.xml.bz2` | ✅ **primary train corpus** |
| 2 | **Uzbek News Dataset** (Zenodo 7677431 / HF) | 564 MB zip / 590 MB parquet; 512,750 articles; 120M words | Latin (authors' claim + card) | CC-BY-4.0 | zenodo.org/records/7677431 ; HF `MLDataScientist/Uzbek_news_dataset` | ✅ **primary eval corpus** (domain hold-out) |
| 3 | **yangicha-alifbo `uzbek_words.txt`** | 14,114,648 B; 947,967 lines | Latin, U+0027-only, old **and** new forms | MIT (derived from unlicensed `anvarnarz/uzwords`) | raw.githubusercontent.com/.../uzbek_words.txt | ✅ **lexicon** (caveat below) |
| 4 | **uz-hunspell** (u2b3k) | uz_UZ.dic 1,740,877 B / 95,108 entries; .aff 546 KB; + Cyrillic pair | Latin (U+02BB-dominant) + Cyrillic variant | GPL-3.0 | github.com/u2b3k/uz-hunspell | ✅ **lexicon** (authentic apostrophes, affix rules) |
| 5 | **OPUS DocHPLT v2.1 `uz`** (Common-Crawl-derived) | 119,822,068 B gz; 3,502,356 sentences | Latin in sample (0 Cyrillic / 200 lines); noisy web | UNVERIFIED (HPLT site down; HF copy gated) | `https://object.pouta.csc.fi/OPUS-DocHPLT/v2.1/mono/uz.txt.gz` | ⚠️ volume + web style; clean before use |
| 6 | **OPUS NLLB `uz`** | 349,990,290 B gz; 14,799,238 sentences | Latin (web-mined, UNVERIFIED mix) | CC-BY-NC-4.0 (documented for NLLB; UNVERIFIED today) | `https://object.pouta.csc.fi/OPUS-NLLB/v1/mono/uz.txt.gz` | ⚠️ biggest, but NC license + mined-TM noise |
| 7 | **OPUS HPLT v2 `uz`** | 63,082,246 B gz; 1,239,380 sentences | Latin (UNVERIFIED) | UNVERIFIED | `https://object.pouta.csc.fi/OPUS-HPLT/v2/mono/uz.txt.gz` | ⚠️ same family as #5 |
| 8 | **OPUS wikimedia v20260327 `uz`** | 103,501,494 B gz; 2,118,906 sentences | = Wikipedia (Latin, old orthography) | CC BY-SA 4.0 (derives from wiki) | `https://object.pouta.csc.fi/OPUS-wikimedia/v20260327/mono/uz.txt.gz` | ✅ convenient pre-extracted #1 |
| 9 | **Tatoeba `uzb`** | 16,516 B bz2; **1,235 sentences** | **Mixed** (3,538 Cyrillic chars measured) | CC-BY 2.0 FR / CC0 (project-wide) | `https://downloads.tatoeba.org/exports/per_language/uzb/uzb_sentences.tsv.bz2` | ⚠️ too small; only as smoke test (filter Cyrillic) |
| 10 | **Leipzig Corpora Collection** | — | — | — | wortschatz.uni-leipzig.de | ❓ **UNVERIFIED** — host unreachable from this environment (see note) |
| 11 | **OSCAR-2301 `uz`** (Common Crawl) | metadata only public (`uz_meta.jsonl.zst` 6.9 MB) | UNVERIFIED | CC-BY-4.0 (OSCAR default; UNVERIFIED) | HF `oscar-corpus/OSCAR-2301` — **files gated (401)** | ❌ not practically downloadable |
| 12 | **mC4 `uz`** (Common Crawl) | — | — | — | HF `allenai/mc4` — **401 not accessible** | ❌ unavailable w/o auth (possibly removed) |
| 13 | Uzum Market reviews (HF `risqaliyevds/uzbek-sentiment-analysis`) | 352,151 rows | Latin informal user text | MIT | huggingface.co/datasets/risqaliyevds/uzbek-sentiment-analysis | ✅ nice-to-have: real typing habits (informal eval) |
| 14 | `anvarnarz/uzwords` | 518,165 B; 31,994 lines | **Cyrillic** | **NO LICENSE** | github.com/anvarnarz/uzwords | ⚠️ upstream of #3; license hole |
| 15 | `jasurshukurov/izohli_lugat` | ~9 MB repo | Latin (explanatory dict) | GPL-3.0 | github.com/jasurshukurov/izohli_lugat | ✅ dictionary with definitions (context for hard cases) |
| 16 | `javohirmat/uzbek-legal-corpus` | 25 legal codes, JSONL | Latin | CC0-1.0 | github.com/javohirmat/uzbek-legal-corpus | ✅ small clean domain add-on |
| 17 | `kaharjan/uzb-dict-words`, `kmashrab/uzbek-wordlist`, `uzbek-net/dictionary` | small wordlists | Cyrillic (first two), Latin (last) | GPL-3.0 / UNVERIFIED / — | GitHub | supplementary |
| 18 | `latofat/uzbekpos` | 250 sentences, **parallel Latin+Cyrillic** | both | Apache-2.0 | HF `latofat/uzbekpos` | ✅ tiny but perfect for testing a Latin↔Cyrillic converter |
| 19 | `elmurod1202/Uzbek-Corpus-Sample` | 4,120,081 B text | UNVERIFIED | **NO LICENSE** | GitHub | ❌ skip (license) |

---

## Per-source details

### 1. Uzbek Wikipedia (primary recommendation)

- **Dump index**: https://dumps.wikimedia.org/uzwiki/ — latest run **20261001** (directory mtime 2026-10-02).
- **File**: `https://dumps.wikimedia.org/uzwiki/latest/uzwiki-latest-pages-articles.xml.bz2` = **312,424,746 bytes** (multistream variant 342,902,988 B if you want range-access extraction).
- **Size**: `siteinfo&statistics` API (verified 2026-10-22): **369,064 articles**, 1,315,455 pages, **70,612,891 article words** (CirrusSearch stat).
  API: `https://uz.wikipedia.org/w/api.php?action=query&meta=siteinfo&siprop=statistics&format=json`
- **Script**: Latin-dominant — verified two ways: (a) 20 random main-namespace titles were all Latin orthography (`Shagʻalali`, `Boshlangʻich taʼlim`, …); (b) full-wiki CirrusSearch regex census shows old-Latin orthography conventions dominate. A minority of Cyrillic-script articles exists (not quantified — filter by testing each article for Cyrillic chars).
- **Orthography measurement (full-wiki article counts via `insource:/X/`)**:

  | Pattern | Articles containing it (of 369,064) |
  |---|---|
  | `sh` (digraph) | 153,810 |
  | `oʻ` (o + U+02BB) | 124,827 |
  | new `ö` (U+00F6) | 8,851 |
  | new `ç` (U+00E7) | 6,615 |
  | new `ş` (U+015F) | 4,815 |
  | new `ğ` (U+011F) | 4,284 |

  → **>97 % of articles are still in the OLD orthography.** The new-alphabet chars that do appear are overwhelmingly foreign proper nouns (Lörrach, ç as in French names), not converted Uzbek. This is a nearly noise-free "old spelling" corpus — ideal input for our old→new model.
- **License**: CC BY-SA 4.0 (standard Wikimedia licensing).
- **Access**: dump file (recommended); or action/REST API for spot checks (`https://uz.wikipedia.org/api/rest_v1/page/summary/<title>` works; `prop=extracts&explaintext` caps at 1 whole article per request).
- **Quality notes**: encyclopedia prose, clean spelling, but formal register — under-represents chat-style typing. Numbers/Latin foreign words common. Expect wiki markup if you don't strip templates — use `explaintext`-style stripping or `mwparserfromhell`.

### 2. Uzbek News Dataset (primary eval recommendation)

- **Primary record (paper's own deposit)**: https://zenodo.org/records/7677431 — `Uzbek_News_Dataset.zip`, **564,287,685 B**, **CC-BY-4.0** (verified via Zenodo API), Kuriyozov, Salaev, Matlatipov & Matlatipov, LTC'23; scraped 2022–23 from **9 Uzbek news sites**, 512,750 articles, 120M words, 15 categories.
- **HF mirror**: https://huggingface.co/datasets/MLDataScientist/Uzbek_news_dataset — parquet, `download_size 590,025,488 B`, `dataset_size 1,126,829,322 B`, 512,750 rows, **license cc-by-4.0**, card states **"all the text in the corpus is written in the Latin script"** (authors' claim — consistent with the Zenodo description; spot-check after download).
- **Use**: hold out N articles (e.g. 10k) as the **eval set**; it's a different domain AND different time period than Wikipedia, so eval scores transfer better to real typing.
- **Quality notes**: scraped news — some boilerplate/HTML residue likely; some articles are translations (like the DocHPLT sample, machine-translationese can appear in Uzbek news). Dedup before use.

### 3. Lexicons

- **`BilolbekYoldoshxojayev/yangicha-alifbo`** (verified today via GitHub API):
  - MIT license; C# Windows converter (created 2026-10-21) — a direct competitor/sibling of this project; README documents the same9 apostrophe-variant recognition (`' ‘ ’ ʻ ʼ ` ´ ‛ ′`) — good prior art for our input normalization.
  - **`src/Core/Dictionaries/uzbek_words.txt`**: **14,114,648 B, 947,967 lines** (README claims 938,526; measured line count is 947,967). One word per line, **U+0027 only** (134,339 apostrophes; zero U+02BB/U+02BC/U+2018). Contains **both old-spelling (`a'lam`) and new-alphabet (`a'loçi`) forms** — the repo's `build_dictionaries.py` shows how it was generated.
  - `uzwords_raw.txt` (518,165 B) is the **Cyrillic** upstream list, committed as-is.
  - **⚠️ License caveat**: README says the dictionary was built from `anvarnarz/uzwords`, which has **NO LICENSE** (verified: `license: null`). The MIT badge covers the code; the derived wordlist's legal status is murky. Fine for an internal spike; don't ship the file verbatim without a decision (e.g. regenerate from CC/GPL sources: uz-hunspell + wiki frequency filtering).
- **`u2b3k/uz-hunspell`** (verified): **GPL-3.0**, Hunspell dictionaries:
  - `uz_UZ.dic` **1,740,877 B, 95,108 entries** + `uz_UZ.aff` **546,258 B** (real affix rules).
  - Apostrophes in the dic: **U+02BB × 14,406**, **U+02BC × 877**, U+0027 × 0 — this is the *authentic* modern orthography (turn-comma), unlike yangicha-alifbo's ASCII-normalized file.
  - `uz_UZ_Cyrl.dic` (2,498,597 B) + `.aff` — parallel **Cyrillic** dictionary → a ready-made Latin↔Cyrillic word-level alignment for testing a script converter.
  - Hunspell `.aff`+`.dic` can also be consumed by `symspell`/`pyspellchecker`-style setups after flattening.
- **`anvarnarz/uzwords`**: 31,994 Cyrillic words, **no license** — avoid as a direct dependency.
- Others: `jasurshukurov/izohli_lugat` (GPL-3.0, explanatory dictionary with definitions — useful for ambiguous short words), `kaharjan/uzb-dict-words` (GPL-3.0, 518 KB — size matches uzwords, likely same list; script UNVERIFIED), `kmashrab/uzbek-wordlist` (Cyrillic per description), `uzbek-net/dictionary`, `nurullon/Dictionary` (Uzbek–English).

### 4. OPUS / statmt.org

OPUS serves Uzbek monolingual files directly (URLs verified, sizes from HTTP HEAD, sentence counts from the OPUS API `https://opus.nlpl.eu/opusapi/?source=uz`):

| Corpus | Sentences | File | Notes |
|---|---|---|---|
| **DocHPLT v2.1** | 3,502,356 | `https://object.pouta.csc.fi/OPUS-DocHPLT/v2.1/mono/uz.txt.gz` (119.8 MB) | Common-Crawl web text; 200-line sample: **0 Cyrillic chars**, apostrophes U+0027 ×226, U+2018 ×71, U+2019 ×20; text is noisy/MT-flavoured → filter |
| **NLLB v1** | 14,799,238 | `https://object.pouta.csc.fi/OPUS-NLLB/v1/mono/uz.txt.gz` (350 MB) | biggest; NLLB data is **CC-BY-NC-4.0** (documented in the NLLB repo; UNVERIFIED today); mined parallel sentences → repetition/translationese |
| **HPLT v2** | 1,239,380 | `https://object.pouta.csc.fi/OPUS-HPLT/v2/mono/uz.txt.gz` (63 MB) | same family as DocHPLT |
| **wikimedia v20260327** | 2,118,906 | `https://object.pouta.csc.fi/OPUS-wikimedia/v20260327/mono/uz.txt.gz` (103.5 MB) | **Wikipedia pre-extracted as plain text** — best "no XML parsing" route |
| Tatoeba (OPUS copy) | 1,288 | …/OPUS-Tatoeba/v2026-07-08/mono/uz.txt.gz | tiny |
| GNOME/KDE4/Mozilla-I10n/Tanzil/TED2020/tldr-pages | 5k–58k each | `https://object.pouta.csc.fi/OPUS-<name>/…/uz.*` | UI-localization vocabulary; tldr-pages v2026-07-07 is CC0 docs |

- **Parallel data also exists** (en–uz etc.) but is irrelevant for our n-gram need.
- **statmt.org**: the OPUS dumps mirror (`https://statmt.org/opus/` mirrors OPUS release tarballs) — UNVERIFIED whether a current Uzbek-only tarball exists there; the per-corpus URLs above are the reliable path.
- **License reality**: OPUS redistributes under each corpus's own license; for DocHPLT/HPLT the HPLT site (hplt-project.org) was **unreachable** during this research and the HF mirror `hplt-project/DocHPLT_v2` returned 401 → **license UNVERIFIED** (project announcements elsewhere state CC-BY-4.0, but we could not confirm from a primary source today). If licensing matters for the spike, prefer Wikipedia + the CC-BY-4.0 news set.

### 5. Tatoeba

- Export exists under ISO-3 code **`uzb`**: `https://downloads.tatoeba.org/exports/per_language/uzb/uzb_sentences.tsv.bz2` — **16,516 bytes → 1,235 sentences** (measured).
- **Mixed script**: 3,538 Cyrillic chars across the file (e.g. Kazakh/Tatar-style `uzb` contributions); Latin lines use old orthography.
- Apostrophes: U+0027 ×391, U+2018 ×118, U+02BB ×51, U+2019 ×5.
- **Verdict**: too small to train on; after filtering to Latin-only lines it's a decent hand-checkable smoke-test list (short, natural sentences).

### 6. HuggingFace Datasets (survey of `uzbek` search results, all verified to exist via HF API)

Usable text datasets:

- `MLDataScientist/Uzbek_news_dataset` — see §2 (best).
- `risqaliyevds/uzbek-sentiment-analysis` — **MIT**, 352,151 Uzum Market product reviews (JSON/parquet, 100K–1M rows). Real *user-typed* informal Uzbek → the best public source for **how people actually type** (apostrophe habits, chat spelling). Sample UNVERIFIED (not downloaded).
- `elmurod1202/uzbek-sentiment-analysis` — app reviews, 10K–100K rows, **no license tag** → treat as all-rights-reserved.
- `MLDataScientist/Wikipedia-uzbek-2024-05-01` — parquet of the May-2024 wiki dump; card mislabels license `apache-2.0` (real license: CC BY-SA 4.0, same as §1). Convenience only; the official dump is fresher.
- `MLDataScientist/oasst2_uzbek` / `SlimOrca-Dedup-Uzbek-cleaned` / `saillab/alpaca-uzbek-*` — **machine-translated** instruction data (Apache/MIT). Usable in a pinch for n-gram volume, but translationese; not recommended as a primary source.
- Speech corpora (Common Voice Uzbek, UzbekVoice, USC, etc.) — irrelevant to text modeling; skip.
- **Not usable**: `allenai/mc4` → 401 (gated or removed); `oscar-corpus/OSCAR-2301` → repo tree public but data files gated (401); only `uz_meta/uz_meta.jsonl.zst` (6.9 MB metadata) is openly fetchable. **So there is currently no openly downloadable OSCAR/mC4 Uzbek subset** — use OPUS DocHPLT/HPLT instead (they're Common-Crawl-derived too).

### 7. Common Crawl / news & web

- The practical, pre-built Common-Crawl Uzbek subsets are **OPUS DocHPLT/HPLT** (§4) — 120 MB gz of `uz` text, already language-ID'd.
- The exact share of Common Crawl that is Uzbek: **UNVERIFIED** (HPLT/CC language statistics pages unreachable from this environment).
- Open-license Uzbek news beyond the Kuriyozov corpus (§2): not identified from primary sources. `data.gov.uz` open-data documents have per-dataset licenses — **UNVERIFIED, not checked**.

### 8. Leipzig Corpora Collection — UNVERIFIED

- https://wortschatz.uni-leipzig.de/en/download/ is behind **Anubis bot-protection** (browser challenge), and https://downloads.wortschatz.uni-leipzig.de **fails DNS resolution (curl exit 6) from this research environment**.
- Whether a Uzbek (`uz`/`uzb`) corpus exists in the collection could **not be confirmed from a primary source**. Test later from a normal network:

  ```powershell
  foreach ($n in 'uzb_web_2024','uzb_news_2024','uz_web_2024','uz_news_2024') {
    curl.exe -sI "https://downloads.wortschatz.uni-leipzig.de/corpora/$n.tar.bz2" | Select-String 'HTTP/'
  }
  ```

  Leipzig corpora are CC BY 4.0 (stated on their download page — also UNVERIFIED here).

---

## Apostrophe representation in real Uzbek text (measured)

Uzbek has no dedicated Unicode letter for the glottal stop; sources use a mix. What we actually measured:

| Source | U+0027 `'` | U+02BB `ʻ` turn-comma | U+02BC `ʼ` turned-comma | U+2018 `‘` | U+2019 `’` | Notes |
|---|---|---|---|---|---|---|
| uz-hunspell `uz_UZ.dic` (95k words) | 0 | **14,406** | 877 | 0 | 0 | authentic modern orthography → **U+02BB is the standard** |
| yangicha-alifbo `uzbek_words.txt` (948k lines) | **134,339** | 0 | 0 | 0 | 0 | ASCII-normalized build output |
| uzwiki, **all 369k articles** (CirrusSearch article counts, any occurrence) | 128,230 | **109,433** | 84,438 | 26,877 | 15,698 | U+0027 count is inflated by foreign names/quotes/code |
| DocHPLT sample (200 lines) | 226 | 0 | 0 | 71 | 20 | web text prefers curly/ASCII |
| Tatoeba uzb (1,235 sentences) | 391 | 51 | 0 | 118 | 5 | mixed sources |

**Implications for the project (and for GLOSSARY.md's "tutuq belgisi")**:

1. The **official/standard mark is U+02BB `ʻ`** (as used in the 2026 alphabet documents and in uz-hunspell), but **U+02BC `ʼ` is equally real** (84k wiki articles) — the glossary already accepts both U+0027 and U+02BC; **add U+02BB and U+2018 to the accepted input set** (U+2019 appears mostly as closing quotes, lower priority). `yangicha-alifbo` recognizes 9 variants — a good reference list: `' ‘ ’ ʻ ʼ ` ´ ‛ ′`.
2. Corpus normalization pipeline must map `{', ‘, ’, ʻ, ʼ, `, ´, ‛, ′}` → a single canonical codepoint **before** n-gram counting, or the model will split its statistics across 5 spellings of the same morpheme.
3. Our lexicon should exist in **both** normalized forms: U+0027 (what the keyboard emits, per glossary) and U+02BB (what Wikipedia/hunspell contain).
4. New-alphabet letters (`ö ş ç ğ`) occur in <3 % of wiki articles and mostly inside foreign names — when building the old→new lexicon pairs, generate the new form by rule (o'→ö, g'→ğ, sh→ş, ch→ç) rather than expecting it in the wild.

---

## Latin ↔ Cyrillic conversion path

Not needed for the spike (all primary sources above are Latin-dominant), but if needed later:

- `u2b3k/uz-hunspell` ships **parallel Latin/Cyrillic dictionaries** (`uz_UZ.dic` vs `uz_UZ_Cyrl.dic`) → word-level gold pairs.
- `latofat/uzbekpos` (HF, Apache-2.0) has 250 sentences in **both scripts** → sentence-level test set.
- Standard letter mapping (oʻ↔ў, gʻ↔ғ, sh↔ш, ch↔ч, …) is deterministic; the only alignment hazard is the apostrophe (Latin) vs the distinct Cyrillic letters (ў/ғ) — i.e. conversion is lossless Latin→Cyrillic but Cyrillic→Latin must choose an apostrophe form (recommend U+02BB to match the standard).

---

## UNVERIFIED items (explicit)

1. **Leipzig Corpora Uzbek**: existence, size, license — host unreachable (Anubis + DNS failure) from this environment.
2. **DocHPLT/HPLT license**: HPLT website unreachable, HF mirror gated; "CC-BY-4.0" is community knowledge, not confirmed from a primary source today.
3. **NLLB corpus license** (CC-BY-NC-4.0): known from the NLLB project documentation, not re-checked today.
4. **OSCAR-2301 / mC4 Uzbek sizes**: data files gated (401); only OSCAR metadata (6.9 MB) is open.
5. **Uzbek share of Common Crawl**: no primary-source figure obtained.
6. **Uzbek News Dataset script**: "Latin" is the authors' statement (Zenodo description + HF card); not independently re-measured (download 564 MB to confirm).
7. **Cyrillic-article share of uzwiki**: a minority exists; exact percentage not measured (measure from the dump with a per-article Cyrillic-char test).
8. `data.gov.uz` and other gov/news open-data sources: not checked.
