# ruutaccess

A hacker-themed VIM training game that runs natively in your terminal.

You are a black-hat operator infiltrating corporate networks. Each mission is a file you need to edit under time pressure using real vim motions. Master the keyboard. Beat the clock. Leave no traces.

## Features

- 30 missions across 6 tiers: Script Kiddie → Rookie → Black Hat → Grey Hat → White Hat → Elite
- Real vim engine: hjkl, word motions, operators, text objects, find, macros, dot repeat, named registers
- Skill tree that unlocks as you use motions in missions
- Achievements for ghost runs, speed runs, macro usage, and streaks
- Fully native TUI — runs in any terminal, no browser, no Electron

## Install

### From source (requires Rust 1.70+)

```bash
git clone https://github.com/yourusername/ruutaccess
cd ruutaccess
cargo build --release
./target/release/ruutaccess
```

### Via cargo install

```bash
cargo install --git https://github.com/yourusername/ruutaccess
ruutaccess
```

Save data is stored at `~/.ruutaccess/save.toml`.

## How to play

1. Select **MISSION BOARD** from the main menu
2. Choose a mission and press Enter
3. Read the briefing — understand what the file should look like when done
4. Edit the file using vim motions in the terminal
5. Save with `:wq` to complete the mission (or `:q!` to abort)
6. Check the debrief for your time, XP earned, and any achievements unlocked

## Controls

### Navigation
| Key | Action |
|-----|--------|
| `j` / `k` | Move down / up |
| `j` / `k` / arrows | Scroll skill tree and achievements |
| Enter | Select / confirm |
| `q` / Esc | Back / cancel |

### Normal mode
| Motion | Description |
|--------|-------------|
| `h` `j` `k` `l` | Move cursor |
| `w` `b` `e` | Word forward / back / end |
| `0` `$` | Line start / end |
| `gg` `G` | File start / end |
| `f{c}` `F{c}` | Find character forward / back |
| `;` `,` | Repeat find / reverse find |
| `{N}{motion}` | Repeat motion N times |

### Operators (combine with motions)
| Key | Description |
|-----|-------------|
| `d{motion}` | Delete |
| `c{motion}` | Change (delete + enter Insert) |
| `y{motion}` | Yank (copy) |
| `dd` `yy` | Delete / yank line |
| `D` | Delete to end of line |
| `x` `X` | Delete char forward / back |
| `p` `P` | Paste after / before cursor |

### Text objects (use after `d`, `c`, `y`)
| Key | Description |
|-----|-------------|
| `iw` `aw` | Inner / around word |
| `i"` `a"` | Inner / around double quotes |
| `i'` `a'` | Inner / around single quotes |
| `i(` `a(` | Inner / around parentheses |
| `i{` `a{` | Inner / around braces |

### Advanced
| Key | Description |
|-----|-------------|
| `r{c}` | Replace character under cursor |
| `u` `Ctrl-r` | Undo / redo |
| `.` | Repeat last change |
| `"a` | Select named register a–z (use before y/d/p) |
| `q{a-z}` | Start recording macro into register |
| `q` (while recording) | Stop recording |
| `@{a-z}` | Play macro from register |
| `@@` | Replay last macro |

### Insert mode
| Key | Description |
|-----|-------------|
| `i` `a` | Insert before / after cursor |
| `I` `A` | Insert at line start / end |
| `o` `O` | Open new line below / above |
| Esc | Return to Normal mode |

### Command mode
| Command | Description |
|---------|-------------|
| `:wq` | Save and complete mission |
| `:w` | Save (without completing) |
| `:q!` | Abort mission |

### Hints
| Key | Description |
|-----|-------------|
| `?` | Toggle hint (costs Ghost achievement) |
| `?+` | Reveal full hint |

## Achievements

| Achievement | How to earn |
|-------------|-------------|
| **Ghost** | Complete a mission without using any hints |
| **Blind Run** | Complete without revealing any hints |
| **No Retreat** | Complete without pressing undo (`u`) |
| **Speed Daemon** | Beat par time on 5 missions |
| **Elite Streak** | 5 consecutive ghost + under-par completions |
| **Deep Cover** | Complete all missions in a pack |
| **Macro Lord** | Complete a mission using macros |
| **One Shot** | Complete a mission on the first attempt |

## Building for distribution

```bash
cargo build --release
# Binary at target/release/ruutaccess (~1-3 MB stripped)
```

The release binary is fully self-contained — no runtime dependencies.

## License

MIT
