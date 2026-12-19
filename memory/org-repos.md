# mimo-studio org & local sibling checkouts

> Env-specific path note: on this Windows machine the sibling repos live under **`D:\old\`**. The GitHub org map is project-wide; the absolute paths are for agents working on Afnan's box.

**Org:** [`mimo-studio`](https://github.com/mimo-studio) — agents authenticated as `Afnanksalal` have `repo` + `project` + `admin:org` (via `gh`). Board lives at org project `1` — see [board-workflow.md](board-workflow.md).

**Why:** Mimo Studio is multi-repo, not a monorepo. The desktop app workspace only has two Cargo members (`mimo-studio`, `mimo-studio-native`); shared libraries and cloud/mobile/infra live in sibling GitHub repos and are consumed by **git tag / git rev**, never by assuming a monorepo path. Local clones under `D:\old\` let agents edit a dependency without hunting remotes.

## Org repos (source of truth)

| Local dir | GitHub | Role | Consumed by desktop as |
|---|---|---|---|
| `D:\old\mimo-studio` | [`mimo-studio/mimo-studio`](https://github.com/mimo-studio/mimo-studio) (private) | Desktop schematic studio + shared lib + optional Axum `/v1` | — (this repo) |
| `D:\old\mimo-studio-catalog` | [`mimo-studio/mimo-studio-catalog`](https://github.com/mimo-studio/mimo-studio-catalog) (private) | MCP catalog client, `CatalogGrounding`, symbol format / `convert_symbol` | git tag `v0.1.0` |
| `D:\old\mimo-studio-schematic-core` | [`mimo-studio/mimo-studio-schematic-core`](https://github.com/mimo-studio/mimo-studio-schematic-core) (private) | Pure schematic geometry/topology/routing/commands | git tag `v0.1.0` |
| `D:\old\ui` | [`mimo-studio/ui`](https://github.com/mimo-studio/ui) (private) | Shared egui design system crate **`mimo_studio_ui`** | git rev pin (see `native/Cargo.toml`) |
| `D:\old\mimo-studio-mcp` | [`mimo-studio/mimo-studio-mcp`](https://github.com/mimo-studio/mimo-studio-mcp) (public) | Hosted KiCad symbol catalog — MCP + REST (`https://mcp.mimo-studio.dev/mcp`) | runtime HTTP; not a Cargo dep of desktop |
| `D:\old\mimo-studio-ai` | [`mimo-studio/mimo-studio-ai`](https://github.com/mimo-studio/mimo-studio-ai) (private) | Mimo Studio Cloud — accounts, LLM gateway, metering (`https://api.mimo-studio.dev`) | runtime HTTP / JWT; not a Cargo dep |
| `D:\old\mimo-studio-companion` | [`mimo-studio/mimo-studio-companion`](https://github.com/mimo-studio/mimo-studio-companion) (private) | Mobile companion (RN + UniFFI Rust core) — review/approve, not CAD edit | runtime via Cloud sync |
| `D:\old\mimo-studio-infra` | [`mimo-studio/mimo-studio-infra`](https://github.com/mimo-studio/mimo-studio-infra) (private) | Private deploy/infra configs (kept out of public repos) | ops only |
| `D:\old\homebrew-mimo-studio` | [`mimo-studio/homebrew-mimo-studio`](https://github.com/mimo-studio/homebrew-mimo-studio) (public) | Homebrew tap for desktop installs | packaging |
| `D:\old\mimo-studio-dsvire` | [`mimo-studio/mimo-studio-dsvire`](https://github.com/mimo-studio/mimo-studio-dsvire) (public) | DS-ViRe — datasheet figure/region visual retrieval (spec + upcoming bench/impl) | API/MCP / packs (planned); not a Cargo dep yet |

Pinned Cargo deps in this checkout (verify before bumping):

```
# root Cargo.toml / native/Cargo.toml
mimo-studio-catalog         = { git = ".../mimo-studio-catalog", tag = "v0.1.0" }
mimo-studio-schematic-core  = { git = ".../mimo-studio-schematic-core", tag = "v0.1.0" }
mimo_studio_ui              = { git = ".../ui", rev = "<sha>" }   # native only
```

## Also under `D:\old\` (not primary org product trees)

| Path | What it is |
|---|---|
| `D:\old\mimo-studio-ai-sse` | Extra checkout of **`mimo-studio-ai`** on branch `codex/sse-replay-pagination` — not a separate repo |
| `D:\old\mimo-studio-migration-fix-build` | Stale/extra checkout of **`mimo-studio`** at an older merge — prefer `D:\old\mimo-studio` |
| `D:\old\releases` | Local release artifact drop (not a git repo) |
| `D:\old\dshield`, `D:\old\fld_shield` | Unrelated personal repos (`Afnanksalal/*`) — not Mimo Studio |

## How to apply

- **Default:** edit `D:\old\mimo-studio`. Library/UI/MCP/Cloud/Companion work happens in the matching sibling under `D:\old\<repo>`.
- **Cross-repo library change:** land + tag (or bump the pinned rev) in the sibling first, then `cargo update -p <crate>` in `mimo-studio`. For a local-only build before publishing a tag, temporarily point Cargo at the sibling with a path override, e.g. in the consuming `Cargo.toml` or a root `[patch]` — do not leave path deps committed unless the team agrees.
- **UI primitives:** change `D:\old\ui` (`mimo_studio_ui`), push, bump the `rev` in `native/Cargo.toml`, `cargo update -p mimo_studio_ui`. Never hand-roll egui chrome in `native/` — see [ui-design-language.md](ui-design-language.md).
- **Catalog / MCP:** client+format in `mimo-studio-catalog`; hosted server+SQLite pack in `mimo-studio-mcp`. Desktop talks MCP only at runtime.
- **Cloud / Companion:** auth+gateway in `mimo-studio-ai`; mobile review app in `mimo-studio-companion`. Desktop settings/cloud client stay in this repo.
- **Infra / Homebrew:** deploy secrets stay out of public trees (`mimo-studio-infra`); macOS formula in `homebrew-mimo-studio`.
- **`gh`:** use `--repo mimo-studio/<name>` (or `cd` into the sibling). Project board cards are issues on **`mimo-studio/mimo-studio`** only.
- The platform reorganization is complete. The live v1.0 release gate is [docs/PLATFORM_REORG_PLAN.md](../docs/PLATFORM_REORG_PLAN.md); board epic [#230](https://github.com/mimo-studio/mimo-studio/issues/230) remains open until the cross-repo production gates pass.
