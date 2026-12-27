# PiStudio — Product Architecture & Development Roadmap

> PiStudio is the product name for this fork. The existing upstream engine and workspace are the foundation; this roadmap extends them rather than replacing them.
>
> This repository is a GPL-3.0 derivative. Preserve upstream copyright/license notices, document PiStudio modifications, and do not imply Roblox endorsement.

## Product goals

1. Keep the existing Roblox-compatible editor, renderer, DataModel, Luau runtime, physics, Play mode, Toolbox, plugins, mobile UI, and browser build working.
2. Make PiStudio's AI understand the complete open place and its systems before changing anything.
3. Turn every user request into an evolving project plan, not a disconnected one-shot code response.
4. Connect Gemini and OpenAI-compatible providers directly through BYOK APIs. Normal AI use must not require an external MCP client/server.
5. Make the Android-tablet and browser workflow usable on Android tablets with limited memory and no desktop build machine.
6. Validate changes with focused tests, editor self-tests, Play runs, screenshots, and rollback.

## Existing capabilities discovered in this repository

- Rust workspace with the editor in `src/` and engine/core/render/physics/player/account/network crates in `crates/`.
- Browser/WASM editor in `crates/rustudio-web` and `web/`; WebGPU with WebGL2 fallback.
- Existing AI Assistant in `src/assistant/`, including Roblox Assistant and BYOK provider support for Gemini, OpenAI, Anthropic, and custom OpenAI-compatible endpoints.
- Existing AI tool adapters in `src/assistant/tools.rs` and procedural generation tools in `src/assistant/gen_tools.rs`.
- Existing direct editor/DataModel operation infrastructure in `src/mcp/`; the AI integration should call shared in-process editor operations, not require a separate MCP server.
- Existing Creator Store/Toolbox integration in `src/toolbox/` and Roblox account/API code in `crates/rustudio-account`.
- Existing project, Explorer, Properties, Script Editor, Play, Output, mobile/touch, and self-test systems.

## Target architecture

### 1. PiStudio product shell

- Replace user-facing legacy identity with PiStudio in a controlled branding pass: app title, start page, web title/manifest, About screen, visible labels, icons, and docs.
- Keep internal Rust crate/package identifiers stable initially. Renaming crates, binary names, data directories, update channels, or protocol identifiers is a separate migration with compatibility tests.
- Preserve attribution and GPL notices. Add a clear "PiStudio modifications" section.

### 2. Project Understanding Engine

Build on the existing DataModel and editor APIs.

- **Project Scanner:** enumerate services, instances, scripts, modules, attributes, tags, assets, remotes, UI trees, and relevant settings.
- **System Registry:** group related objects into systems such as combat, inventory, economy, quests, saving, UI, NPCs, and VFX.
- **Dependency Graph:** record script requires, remote usage, event connections where discoverable, object references, and service dependencies.
- **Issue Index:** detect missing references, duplicate names, disabled scripts, broken hierarchy assumptions, suspicious remotes, unused assets, and static Luau diagnostics.
- **Project Snapshot:** store a compact, versioned summary plus hashes; refresh only changed areas.

### 3. Living Plan & Task Engine

- Convert each request into goal, scope, affected systems, prerequisites, ordered tasks, acceptance checks, and rollback points.
- Merge new requests into the active plan; preserve earlier decisions and constraints.
- Mark tasks as planned, running, blocked, verified, or reverted.
- Ask only when an ambiguity could cause destructive, security-sensitive, or irreversible changes.
- Never claim a change is complete until tests or explicit verification support it.

### 4. AI Provider Router

- Reuse and extend `src/assistant/byok.rs`; do not create a second unrelated provider stack.
- Support Gemini API and OpenAI API directly, plus existing compatible providers.
- Route cheap classification and summarization to fast/low-cost models; use stronger reasoning for architecture and difficult debugging.
- Keep API keys out of source control, logs, project snapshots, and browser-visible server configuration.
- Show provider, model, usage estimate, request status, and quota errors clearly.
- Allow mobile users to enter API keys in PiStudio settings; ChatGPT mobile subscription is not an API key.

### 5. Context & quota efficiency

- Send only the active request, relevant project summary, changed files/instances, dependency neighborhood, and required tool schemas.
- Cache project summaries and stable system instructions by hash.
- Use deterministic scanners and validators before spending tokens.
- Summarize old conversation turns into durable project decisions; retain exact source paths and object IDs for retrieval.
- Cap large tool outputs and paginate DataModel/asset results.

### 6. Direct editor execution — no MCP dependency

- Extract/reuse shared editor operations as an internal command service.
- AI tools call the open editor's DataModel directly through typed operations.
- Every operation carries target instance identity, expected state/version, and a transaction/change-set ID.
- Provide preview/dry-run, approval for destructive changes, apply, verify, and undo.
- Keep the existing MCP server optional for external integrations, but PiStudio's built-in AI must work with it disabled.

### 7. Roblox ecosystem

- Reuse the existing Toolbox and account clients for Creator Store search, inventory, asset metadata, and downloads.
- Use Roblox Open Cloud only for supported cloud operations (publishing, place/asset operations, data APIs); do not pretend it replaces arbitrary live DataModel editing.
- Add asset safety checks: class/type, creator, moderation/availability, dependency list, size, and license/usage metadata where available.
- Never insert a model into the open place without showing its source and intended insertion point when the action is consequential.

### 8. Verification and recovery

- Capture a pre-change snapshot and change-set.
- Run formatting, focused Rust tests, Luau analysis, DataModel integrity checks, and relevant editor self-tests.
- For visual/editor changes, capture screenshots and inspect them; for gameplay changes, run a representative Play test and inspect Output.
- Compare before/after instance counts and affected paths.
- Offer one-click rollback for the last AI change-set.
- Record verification evidence in the task history.

### 9. Android/tablet performance

- Keep the existing WASM/mobile UI as the starting point.
- Provide compact tablet layout, collapsible panels, touch-friendly selection, and virtual keyboard support.
- Limit simultaneous large asset previews and AI context payloads.
- Prefer incremental scans and background jobs; avoid loading the full API dump or all assets into every AI request.
- Treat browser storage as a cache, not the only copy of a project; encourage export/save checkpoints.

## Development phases

### Phase 0 — Baseline and safety
- Confirm the exact upstream base, current branch, local modifications, CI status, and build/test commands.
- Keep a clean baseline branch and work only in feature branches.
- Record existing AI, editor, mobile, Toolbox, and web capabilities to avoid duplicate systems.

### Phase 1 — PiStudio identity and architecture foundation
- Add this roadmap and a visible feature/compatibility matrix.
- Audit every user-facing legacy product-name string and asset; prepare a controlled PiStudio branding patch.
- Keep internal identifiers unchanged in this phase.
- Add tests for product title, web manifest/title, and branding resources where applicable.
- Confirm the web build and native checks remain unchanged.

### Phase 2 — Project Scanner v1
- Implement a read-only scan over the current DataModel.
- Produce a compact report: services, instance totals, scripts, remotes, UI roots, assets, and static warnings.
- Add pagination, cancellation, stable instance IDs, and scan caching.

### Phase 3 — Project Memory and Living Plan
- Persist versioned project profile, system registry, constraints, decisions, tasks, issue index, and change history.
- Add incremental refresh based on hashes.
- Add plan merge/update tests so new requests do not erase old requirements.

### Phase 4 — AI tool integration
- Extend existing assistant tools with project summary, system lookup, dependency lookup, scan, plan, preview, apply, verify, and rollback.
- Use in-process editor commands; keep MCP optional.
- Add explicit approval gates for destructive edits and publishing.

### Phase 5 — Roblox asset workflow
- Improve Toolbox search filters, previews, asset details, dependency inspection, and safe insertion.
- Reuse existing Roblox API clients and add tests around rate limits and signed-out states.

### Phase 6 — Automated repair and verification
- Add Luau diagnostics, missing-reference checks, UI hierarchy checks, remote validation hints, and safe repair suggestions.
- Add screenshot/Play verification recipes for common task types.

### Phase 7 — Tablet-first polish
- Tune panel docking, touch selection, keyboard behavior, memory budgets, asset previews, and autosave/export flows.
- Test on a low-memory Android device and mobile browser.

### Phase 8 — Release and maintenance
- Build reproducible web and Android artifacts through CI.
- Maintain upstream sync notes and a documented patch series.
- Publish only after license, security, regression, and performance checks.

## First implementation slice

**Started on `pistudio/phase-01-foundation`.** The first implementation now includes:

- PiStudio product identity in the README, browser document title, web app manifest, web editor header, native window default title, and Android display label.
- A fork notice that preserves upstream copyright attribution, GPL-3.0 licensing, and the distinction from the upstream project.
- `src/assistant/project_scan.rs`: bounded, read-only DataModel inventory with tests for hierarchy counts, scripts, remotes, UI roots, asset classes, duplicate sibling names, and detail truncation.
- A read-only `scan_project` tool exposed to the built-in Assistant and BYOK model providers.

**Intentionally unchanged:** Rust crate/package names, Android package identifier, JNI symbols, legacy internal environment variables, asset filenames, and engine behavior. A PiStudio SVG mark and generated Android launcher icon sizes are now in place; the remaining desktop icon assets will be migrated in a separate pass.

**Next:** run the workspace/wasm checks in CI, fix any failures, then extend the scanner with script metadata and dependency indexing. Do not globally rename Rust identifiers or change engine behavior.

## Definition of done for every phase

- Existing project opens and saves.
- Native and WASM checks relevant to the changed area pass.
- No unrelated systems are removed or hidden.
- User-facing changes are checked on tablet-sized screens.
- AI changes have a preview, a recorded diff, verification evidence, and rollback.
