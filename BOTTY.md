# respect — Project Specs & Coding Guidelines

**Name Origin:** `dis` (disrespect / disassemble) + `re` (reverse engineering) + `spect` (ZX Spectrum).

## Architecture & Scope
- **Backend / Frontend Split:** Strict separation between `respect-core` (pure Rust, zero UI dependencies) and frontends (`respect-tui` first, leaving room for future GUI frontends).
- **Target CPUs:** Start with **Intel 8080** and **Zilog Z80** together, keeping **Sharp LR35902 (Game Boy)** and **Zilog eZ80** (including 16-bit Z80 mode vs. 24-bit ADL mode and `.SIS`/`.LIS`/`.SIL`/`.LIL` suffixes) in mind from day one so we never paint ourselves into a corner.
- **Dynamic Switching:** Switch CPUs, syntaxes (Zilog, Intel 8080, RGBDS), and memory mappings live at runtime.
- **Memory Regions:** Support mapping arbitrary file-offset ranges to virtual address ranges, tagging slices as `CODE`, `DB` (data bytes), or `DW` (data words), and re-syncing disassembly downward from region boundaries.
- **No Decompilation / Full Jump Tracing (Yet):** Focus on clean, accurate disassembly, region mapping, and targeted annotations before adding full control-flow tracing.

## Built-in CPU Entry Points & Annotations
- **Hardware Entry Points (Not-Quite-Vectors):** Built-in special labels for fixed CPU entry addresses—RESET (`0000h`), `RST 08h`..`RST 38h`, NMI (`0066h` on Z80/eZ80), and Game Boy VBlank/Stat/Timer/Serial/Joypad (`0040h`..`0060h`)—rendered distinctly from ordinary user labels.
- **EOL Comments:** Automatic end-of-line comments for:
  - Instructions illegal/undocumented on the active CPU that are legal on a sibling CPU in the family (8080 / Z80 / LR35902 / eZ80).
  - Self-modifying code (writes targeting mapped `CODE` regions).
  - Jumps or calls targeting mid-instruction offsets.

## File Loading, Containers & Prompts
- **Extensible Loaders:** Built to grow into multiple container and executable formats (ZX Spectrum `.SNA`, TRS-80 Model I/III `/CMD`, etc.).
- **48K `.SNA` Snapshots (`49,179` bytes):** Maps `0x0000..0x001B` (27-byte register header) as `DB` and `0x001B..0xC01B` to `0x4000` as `CODE`. Because `.SNA` detection by size/extension isn't 100% deterministic, prompt the user to confirm applying the `Z80 + Zilog` defaults (or keeping their current CPU/syntax).
- **128K `.SNA` Snapshots (`131,103` or `147,487` bytes):** Display a clear `"128K .SNA not yet supported"` status/error message rather than loading as raw bytes.
- **Unified Path & Directory Memory:** Passing a file, `.zip` archive, or directory on the CLI (or via `[o] Open`) works seamlessly—browsing a `.zip` and browsing a directory use the same flat list UI. `[o] Open` must remember the last visited directory (and archive context).

## Decoding & Coding Style
- **Bitfield Tree Decoding:** Decode instructions via tree matching following the official octal bitfields (`x`, `y`, `z`, `p`, `q`) in the CPU manuals, separating decoding into a syntax-neutral IR (`Inst` / `Op` / `Operand`) from syntax formatting.
- **File Size Limit:** Keep every source file strictly between **200 and 240 lines max** (splitting modules cleanly before they bloat).
- **Naming Style:** Short C-style / Tsoding-style variable names (`op`, `pc`, `off`, `len`, `cur`, `idx`, `ctx`, `reg`, `cc`, `buf`) when meaning is clear at a glance; longer explanatory names when domain intent isn't immediately obvious.
- **Imports (`use` style):** Group imports hierarchically by crate/module with braces (e.g., `use crate::{app::App, browser::Browser};`).
- **Compiler Warnings:** Tolerate minor warnings while scaffolding until there's more than a page of them to clean up.
- **Patching Workflow:** Always provide readable unified diffs (`patch -p1`) for manual review/application; only use `cat << 'EOF'` full-file overwrites if manual patching gets tangled.

## TUI & Visual Design
- **Interface Style:** Full-screen `ratatui` + `crossterm` TUI driven by a top button/toolbar bar, menus, and single-key hotkeys—no command box.
- **Toggleable Columns:** Allow toggling visibility of the memory address, file offset, and raw instruction bytes columns.
- **24-bit RGB Color Palette:** Use full 24-bit RGB ANSI colors (`Color::Rgb(r, g, b)`) with dimming, brightening, and fading to convey hierarchy and state.
