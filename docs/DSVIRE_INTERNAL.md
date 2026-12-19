# DS-ViRe internal plans (private)

Public spec: https://github.com/mimo-studio/mimo-studio-dsvire/blob/main/docs/TECHNICAL_BIBLE.md

This file is **Mimo Studio-internal only**: publication plans, product wiring, board work. Do not copy into the public repo.

---

## Paper portfolio

### Paper A (first)

Working title: *Layout-Gated Visual Retrieval for Semiconductor Datasheets*  
Contributions: DS-ViRe v1 + LGPC + baselines + efficiency Pareto  
Venues: EMNLP / ACL Findings / SIGIR / NeurIPS Datasets & Benchmarks

### Paper B

*Type-Routed Indexes for Electronics Figure Retrieval* (EFTRI)

### Paper C

*From Schematic to Datasheet: Cross-Modal Retrieval for EDA*  
Venues: MLCAD / DATE / ICCAD / CVPR workshop

### Paper D (systems)

*Companion Preindexing for Interactive EDA Agents* (COPLOC, TTFF, EGVV)

Do not fragment A before the benchmark exists. A is the notability seed.

## Impact / secondary sources

Wikipedia and similar need secondary coverage. Path: open benchmark adoption, Paper A, public demos, external writeups, other EDA/agent adopters. Not a deliverable checkbox.

## Board

Epic: `DS-ViRe: datasheet visual retrieval` on [project 1](https://github.com/orgs/mimo-studio/projects/1). Keep cards honest as work moves.

## Mimo Studio integration

### Agent tools (planned)

```text
dsvire.search_figures(query, mpn?, types?, k=5) -> Evidence[]
dsvire.get_region(region_id) -> bytes + metadata
dsvire.prefetch_datasheet(mpn|url) -> job_id
```

Wire after catalog MCP when visual confirmation matters (pin conflicts, package checks, app-circuit grounding). Show crop + page citation in chat/inspector. Align with "AI proposes, you approve."

### Desktop UX

- Part inspector: "Show pinout / package from datasheet"
- Chat citations open crop lightbox
- Missing pack: queue cloud/Companion index; text+TOC cold path first

### Config sketch

```toml
[dsvire]
enabled = true
endpoint = "https://dsvire.mimo-studio.dev"
pack_dir = "~/.cache/mimo-studio/dsvire-packs"
verify = true
max_context_figures = 4
```

Env: `MIMO_STUDIO_DSVIRE_ENDPOINT`, `MIMO_STUDIO_DSVIRE_API_KEY` (see `memory/env-vars.md` when added).

### Service boundaries (internal)

| Piece | Repo |
|---|---|
| Spec + OSS impl | `mimo-studio-dsvire` (public) |
| Desktop thin client | `mimo-studio` / `mimo-studio-native` (private) |
| Auth / metering / index jobs | `mimo-studio-ai` |
| Optional pack sync / review | `mimo-studio-companion` |

## Phase notes (with papers)

- Phase 2: Paper A + prod hardening + desktop thin client
- Phase 3: Papers B/D + Companion packs + cloud metering
- Phase 4: Paper C cross-modal + leaderboard

Public roadmap stays product/OSS only (corpus, LGPC, API). Keep paper language here.
