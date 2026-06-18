# ruutaccess

[![CI](https://github.com/suttyct/ruutaccess/actions/workflows/ci.yml/badge.svg)](https://github.com/suttyct/ruutaccess/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/suttyct/ruutaccess)](https://github.com/suttyct/ruutaccess/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

A hacker-themed VIM training game that runs natively in your terminal.

You are a black-hat operator infiltrating corporate networks. Each mission is a file you need to edit under time pressure using real vim motions. Master the keyboard. Beat the clock. Leave no traces.

![ruutaccess screenshot](assets/screenshot.png)

---

## Download & Play

No Rust required. Grab the binary for your platform from the [latest release](https://github.com/suttyct/ruutaccess/releases/latest):

| Platform | File |
|----------|------|
| macOS (Apple Silicon) | `ruutaccess-macos-apple-silicon` |
| macOS (Intel) | `ruutaccess-macos-intel` |
| Linux (x86_64) | `ruutaccess-linux-x86_64` |
| Windows (x86_64) | `ruutaccess-windows-x86_64.exe` |

**macOS / Linux — one command:**
```bash
curl -fsSL https://github.com/suttyct/ruutaccess/releases/latest/download/ruutaccess-macos-apple-silicon -o ruutaccess \
  && chmod +x ruutaccess && ./ruutaccess
```
Replace `ruutaccess-macos-apple-silicon` with `ruutaccess-macos-intel` or `ruutaccess-linux-x86_64` as needed.

**Windows — PowerShell:**
```powershell
irm https://github.com/suttyct/ruutaccess/releases/latest/download/ruutaccess-windows-x86_64.exe -OutFile ruutaccess.exe
.\ruutaccess.exe
```

**With Rust installed:**
```bash
cargo install --git https://github.com/suttyct/ruutaccess
```

Save data is stored at `~/.ruutaccess/save.toml`.

---

## Features

- 30 missions across 6 tiers: Script Kiddie → Rookie → Black Hat → Grey Hat → White Hat → Elite
- Real vim engine: hjkl, word motions, operators, text objects, find, macros, dot repeat, named registers
- Skill tree that unlocks as you use motions in missions
- 8 earnable achievements
- Built-in IRC with hacker characters who teach vim through chat logs
- Fully native TUI — runs in any terminal, no browser, no Electron

---

## How to Play

1. Select **MISSION BOARD** from the main menu
2. Choose a mission and press Enter
3. Read the briefing — understand what the file needs to look like
4. Edit using vim motions in your terminal
5. Save with `:wq` to complete (or `:q!` to abort)
6. Check the debrief for time, XP earned, and achievements unlocked

New to vim? Press **4** from the main menu to open the Darknet IRC — hacker characters walk you through all the motions from basics to macros.

---

## Controls

### Navigation
| Key | Action |
|-----|--------|
| `j` / `k` | Move down / up |
| Enter | Select / confirm |
| `q` / Esc | Back / cancel |

### Normal mode
| Key | Description |
|-----|-------------|
| `h` `j` `k` `l` | Move cursor |
| `w` `b` `e` | Word forward / back / end |
| `0` `$` | Line start / end |
| `gg` `G` | File start / end |
| `f{c}` `F{c}` | Find character |
| `;` `,` | Repeat / reverse find |

### Operators
| Key | Description |
|-----|-------------|
| `d{motion}` `dd` | Delete |
| `c{motion}` | Change (delete + insert) |
| `y{motion}` `yy` | Yank (copy) |
| `p` `P` | Paste after / before |
| `D` `x` `X` | Delete to end / char forward / back |

### Text objects
Use after `d`, `c`, `y`: `iw` `aw` `i"` `a"` `i(` `a(` `i{` `a{`

### Advanced
| Key | Description |
|-----|-------------|
| `r{c}` | Replace character |
| `u` `Ctrl-r` | Undo / redo |
| `.` | Repeat last change |
| `"a` | Select named register a–z |
| `q{a-z}` / `q` | Start / stop recording macro |
| `@{a-z}` / `@@` | Play macro / replay last |

### Command mode
| Command | Description |
|---------|-------------|
| `:wq` | Save and complete mission |
| `:w` | Save |
| `:q!` | Abort mission |

---

## Achievements

| Achievement | Condition |
|-------------|-----------|
| Ghost | Complete without using hints |
| Blind Run | Complete without revealing hints |
| No Retreat | Complete without undo |
| Speed Daemon | Beat par time on 5 missions |
| Elite Streak | 5 consecutive ghost + under-par runs |
| Deep Cover | Complete all missions in a pack |
| Macro Lord | Use macros in 3 missions |
| One Shot | Complete on the first attempt |

---

## Build from Source

Requires Rust 1.70+.

```bash
git clone https://github.com/suttyct/ruutaccess
cd ruutaccess
cargo build --release
./target/release/ruutaccess
```

---

## Contributing

Bug reports and pull requests are welcome. For major changes please open an issue first.

- **New missions:** add a `.toml` file to `data/missions/` following the existing format
- **Bug fixes:** include a test if the bug is in the vim engine (`src/engine/mod.rs`)
- **Run tests:** `cargo test`

---

## License

MIT — see [LICENSE](LICENSE).
