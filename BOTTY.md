# respect — Project Specs & Coding Guidelines

**Name Origin:** `dis` (disrespect / disassemble) + `re` (reverse engineering) + `spect` (ZX Spectrum).

## Architecture & Scope
- **Backend / Frontend Split:** Strict separation between `respect-core` (pure Rust, zero UI dependencies) and frontends (`respect-tui` first, leaving room for future GUI frontends).
- **Target CPUs:** Start with **Intel 8080** and **Zilog Z80** together, keeping **Sharp LR35902 (Game Boy)** and **Zilog eZ80** (including 16-bit Z80 mode vs. 24-bit ADL mode and `.SIS`/`.LIS`/`.SIL`/`.LIL` suffixes) in mind from day one so we never paint ourselves into a corner.
- **Dynamic Switching:** Switch CPUs, syntaxes (Zilog, Intel 8080, RGBDS), and memory mappings live at runtime.
- **Memory Regions:** Support mapping arbitrary file-offset ranges to virtual address ranges, tagging slices as `CODE`, `DB` (data bytes), or `DW` (data words), and re-syncing disassembly downward from region boundaries.
- **No Decompilation / Full Jump Tracing (Yet):** Focus on clean, accurate disassembly, region mapping, and targeted annotations before adding full control-flow tracing.

## Built-in CPU Entry Points & Annotations
- **Three-Tier Label System (`Hard` / `Soft` / `User`):**
  - **`Hard` Labels (CPU Hardware Entry Points):** Fixed by the active CPU—`RESET` (`0000h`), `RST 08h`..`RST 38h`, `NMI` (`0066h` on Z80/eZ80), and Game Boy `VBLANK`/`STAT`/`TIMER`/`SERIAL`/`JOYPAD` (`0040h`..`0060h`)—rendered distinctly from ordinary labels.
  - **`Soft` / `Auto` Labels (Format & Platform Symbols):** Automatically populated by container loaders (e.g., `ENTRY` at the stack-popped `PC` in 48K `.SNA` snapshots, plus official Sinclair ZX Spectrum memory regions like `DISPFILE` at `4000h` and `ATTR` at `5800h`, with screen/attribute regions auto-tagged as `DB`).
  - **`User` Labels:** Manually created or renamed labels.
- **System Comments (Read-Only, Toggleable, EOL or Line-Before):**
  - Rendered in a dimmed/faded accent color distinct from user comments, toggleable on/off, and switchable between end-of-line (EOL) and a dedicated line immediately before the instruction.
  - **Useless / Ignored Z80 Prefixes (Two Modes):** Toggle between **(1) Soft-Data Mode**, emitting ignored `DD`/`FD` prefix bytes (before non-`HL` instructions or overridden prefix chains) as 1-byte `DB` directives *without* breaking `CODE` flow, and **(2) Inline Prefix Mode**, keeping them attached to the following instruction's hex bytes column in a distinct highlight color without emitting a separate `DB` line.
  - **Dialect Extension Flagging:** Optional colorizing/flagging of instructions beyond a baseline CPU (non-8080 instructions when viewing Z80, or non-Z80 instructions when viewing LR35902/eZ80) so the "new fancy bits" stand out immediately.
  - **Sibling-CPU Opcodes & Anomalies:** Flag instructions illegal/undocumented on the active CPU that are legal on a sibling CPU, self-modifying code (writes targeting mapped `CODE` regions), and jumps/calls targeting mid-instruction offsets.

## File Loading, Containers & Prompts
- **Extensible Loaders:** Built to grow into multiple container and executable formats (ZX Spectrum `.SNA`, TRS-80 Model I/III `/CMD`, etc.).
- **48K `.SNA` Snapshots (`49,179` bytes):** Maps `0x0000..0x001B` as an **unmapped container header** (`base_pc = None`, rendered as `----` in the address column with a distinct header tint) decomposed into typed `DB`/`DW` fields with `Soft` labels and system comments (`SNA_I`, `SNA_HL'`, ..., `SNA_SP`, `SNA_IM`, `SNA_BORDER`), and maps `0x001B..0xC01B` to `0x4000` as `CODE`. Read `SP` from `0x17..=0x18`; if `SP >= 0x4000`, read stacked `PC` from RAM and jump to it unless `PC < 0x4000` (inside ROM). Prompt the user to confirm applying `Z80 + Zilog` defaults.
- **128K `.SNA` Snapshots (`131,103` or `147,487` bytes):** Display a clear `"128K .SNA not yet supported"` status/error message rather than loading as raw bytes.
- **Unified Path & Directory Memory:** Passing a file, `.zip` archive, or directory on the CLI (or via `[o] Open`) works seamlessly—browsing a `.zip` and browsing a directory use the same flat list UI. `[o] Open` must remember the last visited directory (and archive context).
- **Browser Type-Ahead Jump:** Pressing a letter/digit in the file browser jumps to the first/next entry starting with that character.

## Decoding & Coding Style
- **Bitfield Tree Decoding:** Decode instructions via tree matching following the official octal bitfields (`x`, `y`, `z`, `p`, `q`) in the CPU manuals, separating decoding into a syntax-neutral IR (`Inst` / `Op` / `Operand`) from syntax formatting.
- **File Size Limit:** Keep every source file strictly between **200 and 240 lines max** (splitting modules cleanly before they bloat).
- **Naming Style:** Short C-style / Tsoding-style variable names (`op`, `pc`, `off`, `len`, `cur`, `idx`, `ctx`, `reg`, `cc`, `buf`) when meaning is clear at a glance; longer explanatory names when domain intent isn't immediately obvious.
- **Imports (`use` style):** Group imports hierarchically by crate/module with braces (e.g., `use crate::{app::App, browser::Browser};`).
- **Compiler Warnings:** Tolerate minor warnings while scaffolding until there's more than a page of them to clean up.
- **Editing Workflow:** Guide manual edits first; if falling back to a patch command, ask to see the current file first since cargo fmt or prior edits may have shifted lines.

## TUI & Visual Design
- **Interface Style:** Full-screen `ratatui` + `crossterm` TUI driven by a top button/toolbar bar, menus, and single-key hotkeys—no command box.
- **Toggleable Columns:** Allow toggling visibility of the memory address, file offset, and raw instruction bytes columns.
- **CPU/Syntax Mismatch Warning:** Highlight/tint the syntax indicator when the selected syntax doesn't match the active CPU (e.g., Intel syntax on LR35902 or RGBDS on 8080).
- **Switchable 24-bit RGB Themes:** Support switching between a **ZX Spectrum** inspired palette (cyan, yellow, green, magenta, bright white on black), a **Greenscreen / Phosphor CRT** palette, and a **Classic Terminal** palette, using dimming/brightening/fading for visual hierarchy.
- **Multi-Buffer Tabs & Side-by-Side Comparison:** Support multiple switchable file buffers (e.g., genuine ROM vs. Eastern Bloc clone ROM, or original vs. patched binary) and a toggleable side-by-side split pane comparing either different CPUs/syntaxes on the same file or two different buffers, including a **Next Byte Difference** action (guarded against different file sizes or >50% divergence).
- **Navigation & Dual Goto (`less`-style):** Support `less`-style scrolling/paging (`j`/`k`/arrows for line step, `Space`/`f`/`PageDown` and `b`/`PageUp` for full page, `d`/`u` for half-page—moving `Code/DB/DW` toggle to `D` or `x`—plus `Home`/`<` and `End`/`>` for start/end of buffer) and a dual-target **Goto** modal (`[g]`) switching between **Memory Address** (`PC`) and **File Offset** via `[Tab]`.
