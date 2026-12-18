# respect

![respect — terminal-based microcomputer disassembler](assets/banner.jpg)

A dynamic terminal disassembler for the **Intel 8080**, **Zilog Z80**, **Sharp LR35902 (Game Boy)**, and **Zilog eZ80** CPU families.

`respect` lets you switch target CPUs, assembly syntaxes (Zilog, Intel 8080, RGBDS), and file-offset-to-memory-address regions (`CODE`, `DB`, `DW`) on the fly, with built-in support for browsing directories, `.zip` archives, and 48K ZX Spectrum `.SNA` snapshots.

## Quick Start

```sh
cargo run -- <file_or_zip_or_dir>
```

### Hotkeys
- `c` / `C`: Cycle or pick CPU (`8080`, `Z80`, `LR35902`, `eZ80`)
- `s` / `S`: Cycle or pick Syntax (`Zilog`, `Intel`, `RGBDS`)
- `a`: Toggle 16-bit / 24-bit ADL mode (when `eZ80` is selected)
- `o`: Open file, `.zip` archive, or directory
- `d`: Toggle region kind at cursor (`CODE` → `DB` → `DW`)
- `m`: Map file offset range to virtual base address
- `g`: Jump to hex file offset
- `q` / `Esc`: Quit
