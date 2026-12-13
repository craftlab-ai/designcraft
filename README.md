# DesignCraft

[![CraftLab AI](https://img.shields.io/badge/CraftLab%20AI-Official%20Project-C8F542?style=flat-square&labelColor=0A0A0B)](https://craftlab-ai.github.io/designcraft/)
[![Pure Rust](https://img.shields.io/badge/Rust-100%25%20Native-orange?style=flat-square&logo=rust&labelColor=0A0A0B)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-egui%20%2F%20eframe-3B82F6?style=flat-square&labelColor=0A0A0B)](https://github.com/emilk/egui)
[![MCP](https://img.shields.io/badge/Automation-MCP%20%2B%20Skills-22C55E?style=flat-square&labelColor=0A0A0B)](AGENTS.md)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-A1A7B3?style=flat-square&labelColor=0A0A0B)](Cargo.toml)

**An AI-native infinite-canvas UI design studio built in 100% native Rust on the Craft architecture.**  
Zero Electron. Zero JavaScript. Instant startup, multi-screen Desktop & Mobile flows, one-click Living Design Tokens, command-driven Undo/Redo, MCP automation, and clean HTML export.

🌐 **Landing Page & Live Demo:** https://craftlab-ai.github.io/designcraft/

![DesignCraft Native Rust Infinite Canvas Preview](docs/assets/preview.png)

---

## Live Interface in Action

![DesignCraft Live Usage Demo](docs/assets/demo.gif)

- 🎬 **[Watch Narrated Promo Video (EN, Neural Voice)](docs/assets/promo.mp4)**
- 🖥️ **[Watch Raw Live Interface Walkthrough](docs/assets/walkthrough.mp4)**
- 🌍 **[Translate & Re-render Video in Portuguese (PT-BR) or Any Language](docs/LOCALIZATION.md)**

---

## Why DesignCraft?

| Capability | DesignCraft (100% Native Rust) |
|---|---|
| **Infinite Native Canvas** | Fluid pan/zoom dot-grid canvas rendered directly on GPU via `egui` / `eframe` |
| **Multi-Screen Flows** | Compose linked Desktop and Mobile artboards side by side with live flow connectors |
| **Living Design Tokens** | Switch primary palette, surfaces, typography, and corner radii once — every screen updates instantly |
| **AI & Voice Chat Bridge** | Spawn and edit linked screens via natural language (`agy` CLI + MCP `ui_execute`) guided by [`skills/ui-design/SKILL.md`](skills/ui-design/SKILL.md) |
| **Headless CLI & Clean Export** | `designcraft-cli` exports semantic HTML and exposes a root-sandboxed MCP server |

---

## Workspace Architecture

```text
designcraft/
├── apps/
│   ├── designcraft/        # Native Rust infinite-canvas studio (eframe / egui)
│   └── designcraft-cli/    # Headless HTML exporter & sandboxed MCP server
├── crates/
│   ├── tokens/             # Living Design System tokens (palette, surface, typography, radius)
│   ├── canvas/             # Infinite canvas graph (Screens, UiNodes, FlowLinks)
│   ├── engine/             # Command-driven state machine + atomic Undo/Redo + tests
│   ├── export/             # Semantic HTML/CSS exporter
│   ├── mcp/                # Root-sandboxed MCP automation policy & dispatcher
│   └── ui-egui/            # Dark-studio CraftLab native egui infinite-canvas interface
├── skills/ui-design/       # Domain Skill for token consistency & accessible contrast
├── docs/                   # CraftLab GitHub Pages landing page, media & localization guide
└── scripts/                # Multilingual neural-TTS promo renderer (EN, PT-BR, ...)
```

---

## Quickstart

### Run the Native Desktop Studio

```bash
git clone https://github.com/craftlab-ai/designcraft.git
cd designcraft
cargo run -p designcraft --release
```

### Run Headless CLI & Sandboxed MCP Server

```bash
# Export a sample multi-screen HTML layout headlessly
cargo run -p designcraft-cli -- sample-html ./landing.html

# Start the root-sandboxed MCP server
cargo run -p designcraft-cli -- mcp \
  --automation-read-root ./design \
  --automation-write-root ./export
```

### Run Behavioral Tests

```bash
cargo test
```

---

## Part of CraftLab AI

- Portal: [craftlab-ai.github.io](https://craftlab-ai.github.io/)
- Companion Studio: [IconCraft — Native Rust Icon & Brand-Mark Studio](https://github.com/craftlab-ai/iconcraft)
- Engineering Rules: [`AGENTS.md`](AGENTS.md)

## License

Dual-licensed under **MIT OR Apache-2.0**.
