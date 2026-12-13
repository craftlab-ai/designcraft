# DesignCraft — Agent & Architecture Rules

DesignCraft is an original AI-native UI design studio (inspired by infinite-canvas prompt/voice-to-UI workflows) built in **100% native Rust** following the **Craft architecture**:

1. **Rust Only:** Native desktop UI in `egui`/`eframe` (`crates/ui-egui`). No JS/TS, Electron, Tauri, or WebView.
2. **Command-Driven & Headless-First:** Every UI action, voice instruction, or chat prompt mutates the infinite canvas strictly via registered `designcraft-engine` commands with atomic Undo/Redo.
3. **Living Design System:** All screens and variants consume shared tokens (`crates/tokens`) — palette, typography, radius, spacing — keeping multi-screen flows coherent.
4. **Safe MCP Automation:** `designcraft-cli mcp` MUST require `--automation-read-root` and `--automation-write-root` and refuse file access outside them.
5. **Subscription Chat & Voice Bridge:** Connects to the user's authenticated runtime (e.g. Antigravity CLI `agy`) + local `skills/ui-design/SKILL.md`.
6. **Quality:** Non-test code MUST NOT panic; behavioral integration tests live in `tests/it/main.rs`.
