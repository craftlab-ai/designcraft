---
name: ui-design
description: AI-native UI and multi-screen flow design standards for DesignCraft (infinite canvas composition, living design tokens, responsive layouts, accessibility contrast).
---

# DesignCraft — UI Design Skill

## Core Principles
1. **Token-First Consistency:** Never hardcode random colors or font sizes; always bind screens and components to `DesignTokens`.
2. **Coherent Multi-Screen Flows:** Keep navigation patterns, header heights, spacing rhythm, and surface hierarchy aligned across every screen on the infinite canvas.
3. **Hybrid Control:** Every voice or chat edit dispatches an atomic `designcraft-engine` command so the designer can tweak manually or undo in one click.
4. **Accessible Contrast:** Maintain at least 4.5:1 contrast for body text and 3:1 for interactive controls.
5. **Parallel Variants:** When exploring visual directions, branch into sibling artboards on the canvas rather than overwriting the current screen.
