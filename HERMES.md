# Tokezly — Hermes Project Guide

This is the Hermes-specific operating guide for Tokezly. It is tracked so a new Hermes session inherits the project’s durable engineering, documentation, privacy, and production rules.

## Read first

Before changing code:

1. Read `docs/index.html` and the relevant document under `docs/architecture/`.
2. Read `README.md` and the relevant source/test files.
3. If present, read local-only `CLAUDE.md` and `local/MIND.md` for machine context, but never copy secrets, private paths, or personal notes into tracked files.
4. Check `git status --short`, branch, recent commits, and the project board at `C:\Users\omert\.claude\project-tracking\strum\board.js`.
5. Create or update a board card before starting a multi-step feature.

## Product truth

Tokezly is a local-first dictation product:

```text
Global shortcut -> audio capture -> VAD -> ASR -> optional AI rewrite -> paste
```

- Desktop: Tauri 2, Rust core, React/TypeScript settings and overlay UI.
- Android: Kotlin IME foundation, released separately from desktop.
- Website: static marketing site, released/deployed separately from desktop and Android.
- Standalone mode remains account-free and local-first.
- Managed organization mode is a future product layer, not a replacement for standalone use. Its target is an admin dashboard that manages organizations, users, devices, policy, releases, and audit events.
- Audio, transcripts, clipboard contents, API keys, and local history must not be uploaded by default.

The architectural source of truth is `docs/architecture/current-system.html`; the managed production target is `docs/architecture/managed-platform.html`.

## Documentation is part of implementation

All durable documentation in `docs/` must be HTML, not Markdown.

For every implementation, feature, security, workflow, release, configuration, persistence, or user-visible behavior change:

1. Read `docs/documentation-agent.html`.
2. Pick a documentation level and target before editing implementation.
3. Update the relevant HTML document in the same change.
4. Create `docs/features/<feature-slug>.html` from `docs/templates/feature.html` for meaningful features or cross-cutting changes.
5. Update architecture, security, operations, or release documentation when a boundary/process changes.
6. Run `bun run check:docs` and `bun run check:docs-change`.
7. Record real verification evidence in the feature document and pull request.

Never use a changelog sentence as a substitute for feature, architecture, security, or operations documentation. Never put credentials, private keys, tokens, personal data, or model weights in docs.

## Repository layout

- `src/` — React/TypeScript settings window, overlay UI, stores, generated bindings.
- `src-tauri/` — Rust application core, Tauri configuration, capabilities, bundles.
- `src-tauri/src/actions.rs` — record → transcribe → refine → paste pipeline.
- `src-tauri/src/settings.rs` — settings defaults/migrations and secret boundary.
- `src-tauri/src/refinement.rs` — on-device LLM engine.
- `src-tauri/src/managers/` — audio, ASR model, transcription, and history managers.
- `src-tauri/src/overlay.rs` — non-activating runtime overlay.
- `docs/` — tracked HTML engineering/product/operations/security documentation.
- `local/` — ignored machine scratch; never commit it.
- `.reference/` — ignored upstream/design references; never treat it as product source.

## Engineering rules

- Gather context from real files before editing. Trace symbols and call paths; do not invent interfaces or imports.
- Preserve the local-first boundary. New cloud behavior must be opt-in, documented, and privacy-reviewed.
- API keys must never be returned to frontend JavaScript or written into tracked files.
- Model downloads must use allowed sources and verified integrity metadata.
- Do not weaken the Tauri CSP, asset scope, filesystem capabilities, or update signature checks without an explicit security review and docs update.
- Keep desktop, Android, website, and future control-plane evidence distinct. A green desktop build does not prove an Android release or website deployment.
- Do not perform drive-by refactors. Touch only the files needed by the task.
- Match local style and avoid adding AI/tool attribution in code, docs, commits, PRs, or branches.

## Build and verification

Use Bun. The desktop Vite dev port is `1430` with `strictPort`; diagnose collisions instead of changing the port or falling back.

Relevant commands:

```bash
bun run build
bun run lint
bun run check:translations
bun run check:docs
bun run check:docs-change

cd src-tauri
cargo check
cargo test --lib
cargo clippy
```

On Windows Rust builds, set `LIBCLANG_PATH` to the installed Python clang native directory if the build cannot find libclang.

For behavior changes, use the relevant runtime verification. For Android, build the release APK, install it, and verify it on the intended device. For a website, verify the deployed public URL; a local build is not deployment evidence.

## Release discipline

- Do not commit, push, merge, tag, dispatch releases, publish releases, deploy, or modify GitHub settings unless the user explicitly requests that side effect.
- Desktop version authorities are `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`; keep them synchronized.
- Release workflow/artifact/updater details live in `docs/releasing.html`.
- Before a release, inspect actual workflow results and artifacts. After publishing, fetch and verify public `latest.json` for Windows updater releases.
- Do not claim release or deployment completion without a verifiable URL, tag, workflow ID, artifact list, or equivalent handle.

## Managed production platform

The future managed platform requires a separate control plane and admin dashboard with:

- organizations/tenant isolation
- standards-based identity and roles
- invitations and user lifecycle controls
- device enrollment, keys, revocation, and policy sync
- signed/versioned policy with offline grace behavior
- release rings and client compatibility controls
- audit logs, privacy controls, backups, monitoring, and incident runbooks

Never implement managed-mode account, telemetry, or policy behavior inside a client without updating `docs/architecture/managed-platform.html`, creating a feature document, and testing tenant/role/privacy boundaries.

## Completion standard

A change is complete only when:

- implementation and docs agree;
- relevant tests/build/lint/documentation checks pass;
- security/privacy/rollback impact has been addressed;
- board evidence contains actual commands, results, commits, workflow IDs, release URLs, or device verification where applicable;
- no secret or private machine data was added to tracked files.

If an external credential, device, deployment, or service blocks completion, document the exact blocker and next action. Never fabricate a successful result.
