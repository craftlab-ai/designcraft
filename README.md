# DesignCraft

Estúdio de design de interfaces orientado a linguagem natural, voz e referências visuais em um **canvas infinito**, construído em **100% Rust nativo** seguindo a arquitetura **Craft** (`egui` + motor command-driven + Design System vivo + CLI headless + MCP + Skills).

## Arquitetura do Workspace

- `crates/tokens` — Design System vivo (cores, tipografia, espaçamento, raios de borda e extração de referências).
- `crates/canvas` — Modelo de canvas infinito com múltiplas telas (Web/Mobile), fluxos conectados, nós de UI e variantes paralelas.
- `crates/engine` — Motor command-driven com `Undo/Redo` atômico (fonte única de verdade para GUI, Voz/Chat e CLI).
- `crates/export` — Exportação limpa para HTML/CSS, tokens JSON e estrutura de componentes.
- `crates/mcp` — Servidor MCP com sandbox obrigatório (`--automation-read-root` / `--automation-write-root`).
- `crates/ui-egui` — Interface desktop nativa em `egui`/`eframe` com canvas infinito, inspetor de tokens e painel de chat/voz integrado ao `agy`.
- `apps/designcraft` — Binário desktop nativo.
- `apps/designcraft-cli` — Binário headless e entrypoint `designcraft-cli mcp`.
- `skills/ui-design/SKILL.md` — Skill oficial de design de interfaces e sistemas visuais.
