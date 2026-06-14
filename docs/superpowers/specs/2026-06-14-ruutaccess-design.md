# ruutaccess — Design Spec
_2026-06-14_

## Overview

**ruutaccess** is a native TUI game that teaches vim motions and keybindings through a hacker career narrative. Players progress from Script Kiddie to Elite by completing hacker-themed missions that require real vim skills to complete. The game runs entirely in the terminal, ships as a single Rust binary, and supports community-contributed mission packs via TOML files.

---

## Decisions

| Decision | Choice |
|---|---|
| Delivery | Native TUI (runs in the user's own terminal) |
| Vim learning | Custom vim engine — no real vim installation required |
| Language & framework | Rust + Ratatui |
| Narrative | Hacker career progression (6 ranks) |
| Visual aesthetic | Synthwave / Cyberpunk — neon magenta, cyan, purple on deep black |
| Mission screen layout | Cinematic phases + split editor layout during active mission |
| Gamification | XP + Rank + Achievements + Skill tree |
| Mission structure | Modular TOML mission packs (built-in + community) |
| Architecture | Single binary + runtime TOML mission loader |

---

## Section 1: System Architecture

### Application Loop

The app uses The Elm Architecture (TEA): a single `App` struct holds all game state, an `Event` enum carries keyboard inputs, and an `update()` function produces the next state. Ratatui rerenders on every state change. The vim engine, mission runner, and UI are all fully decoupled — they communicate only through `App` state.

### Module Map

```
src/
  main.rs              — terminal init, event loop, graceful shutdown
  app.rs               — App state struct, update(), screen routing

  engine/
    mod.rs             — Editor struct, buffer, cursor position
    modes.rs           — Normal / Insert / Visual / Command mode FSM
    motions.rs         — h j k l, w b e, f F t T, 0 $, gg G, ...
    operators.rs       — d c y p, ci" ca{ di( and all text objects
    registers.rs       — named registers ("a-"z), yank ring
    macros.rs          — q-record, @-replay, @@

  missions/
    loader.rs          — TOML parser, pack discovery from ~/.ruutaccess/missions/
    runner.rs          — Phase state machine: Briefing → Infiltration → Exfil → Debrief
    validator.rs       — Exact buffer diff and regex pattern validation

  progression/
    player.rs          — XP, rank, completed missions, save/load (~/.ruutaccess/save.toml)
    skill_tree.rs      — Node graph, unlock logic, mastery detection
    ranks.rs           — Rank thresholds and promotion event triggers
    achievements.rs    — Achievement definitions and condition evaluation

  ui/
    theme.rs           — Synthwave colour palette and Ratatui Style constants
    screens/           — One file per screen (main_menu, mission_board, briefing,
                         infiltration, exfil, debrief, skill_tree, achievements)
    components/        — Reusable widgets: editor_widget, chat_bubble, xp_bar,
                         hint_panel, timer, mission_card

  data/                — Built-in mission TOML files (embedded at compile time via include_str!)
```

### Data Flow

```
Keyboard input
    → crossterm Event
    → app.update(event)
        → if on mission screen: engine.handle_key(key) → EditorState
        → if on mission runner: runner.handle_key(key) → MissionPhase
        → else: navigate screens
    → App state updated
    → Ratatui renders active screen from App state
```

The vim engine never imports from `ui/`. The UI reads `EditorState` and `MissionPhase` from `App` — no direct coupling.

---

## Section 2: The Vim Engine

The engine is a modal text editor that lives entirely in memory. The mission runner supplies a starting buffer string; the engine tracks all state from there. No file I/O.

### Modes

| Mode | Entry | Exit |
|---|---|---|
| Normal | default / `Esc` | via `i a o I A O` → Insert; `v V Ctrl-v` → Visual; `:` → Command |
| Insert | `i` (before cursor), `a` (after), `o` (new line below), `I A O` variants | `Esc` |
| Visual | `v` (char), `V` (line), `Ctrl-v` (block) | `Esc`, or operator completes selection |
| Command | `:` | `Enter` (execute) or `Esc` (cancel) |

### Skill Progression by Rank Tier

| Tier | Vim concepts covered |
|---|---|
| Script Kiddie | `h j k l`, `i`, `Esc`, `x`, `dd`, `u`, `:wq`, `:q!` |
| Rookie | `w b e`, `0 $`, `gg G`, `yy p`, `dw`, `ciw`, `A` |
| Black Hat | `f F t T`, `;` `,`, text objects `ci" ca{ di( da[`, `.` repeat |
| Grey Hat | Named registers `"ay "ap`, macros `qq @q @@`, `Ctrl-v` visual block |
| White Hat | `:s/find/replace/g`, `g` commands (`gd`, `gi`), count prefixes `3w 5dd 2yy` |
| Elite | Complex combos, `:%s/`, `gn`, multi-file concepts via simulated buffers |

### Win Condition Validation

Each mission specifies one of two validators:

- **`exact`** — the full buffer must match `expected_buffer` exactly. Trailing newlines on the final line are ignored; all other whitespace is significant.
- **`pattern`** — each line in `expected_patterns` is a regex that must match somewhere in the buffer. Useful for missions where surrounding content can vary.

### Hint System

Each mission defines up to 3 progressive hints:

- Hint 1: free (no XP cost) — directional ("navigate to line 3")
- Hint 2: costs 50 XP — motion hint ("use `ciw` to change the word")
- Hint 3: costs 100 XP — explicit solution ("press `jjciw60Esc`")

Hints are displayed in the right panel of the split layout. Using no hints awards a `ghost` bonus at debrief.

---

## Section 3: The Mission System

### TOML Mission Format

```toml
[mission]
id = "m004_kronos_breach"
title = "Kronos Breach"
pack = "core"
tier = "script_kiddie"      # script_kiddie | rookie | black_hat | grey_hat | white_hat | elite
xp_reward = 300
time_par = 90               # seconds — beating this awards a speed bonus; missions have no hard time limit

[story]
contact = "CIPHER"
briefing = """
MegaCorp's firewall goes dark in 3 minutes.
Their server.conf controls the whole network.
Change the timeout and enable debug mode before
their sysadmin logs back in.
"""
success_msg = "Clean. They'll never know you were there."
fail_msg = "Too slow. System flagged the intrusion."

[editor]
filename = "server.conf"
starting_buffer = """
hostname = "megacorp-prod"
port = 8080
timeout = 30
debug = false
log_level = "warn"
"""

[objective]
description = "Set timeout to 60 and debug to true"
validator = "exact"
expected_buffer = """
hostname = "megacorp-prod"
port = 8080
timeout = 60
debug = true
log_level = "warn"
"""

[[hints]]
text = "Navigate to the timeout line with j"
xp_cost = 0

[[hints]]
text = "Use ciw to change the value"
xp_cost = 50

[[hints]]
text = "Move to timeout: jjciw60Esc — then debug: jciwtrue"
xp_cost = 100

[[achievements]]
id = "speed_demon"
condition = "time < 30"
label = "Speed Demon"
```

### Mission Phases (State Machine)

```
Briefing ──► Infiltration ──► Exfil ──► Debrief
```

1. **Briefing** — full screen. Incoming message from contact rendered with a typewriter effect. Shows objective and required vim skills. `Enter` begins the mission, `q` declines and returns to board.

2. **Infiltration** — split screen (editor left, info right). Timer counts up from 0:00 (no hard time limit — par time is a target, not a deadline). Validator runs on every buffer change; when the win condition is met, the phase auto-advances. Pressing `Esc` from Normal mode in a blank command line offers an abandon option.

3. **Exfil** — 2-second cinematic: "SEVERING CONNECTION..." with an animated progress bar. Builds anticipation before score reveal.

4. **Debrief** — score screen showing: time taken vs par, XP earned (base + speed bonus), hints used (ghost bonus if zero), achievements unlocked this run, skill tree nodes newly unlocked. `Enter` → next mission, `t` → skill tree, `q` → mission board.

### Mission Board

The hub between missions. Missions are displayed as a styled list grouped by tier. Completed missions show a checkmark and final score. Locked missions are dimmed with rank requirement shown. Community packs appear as separate sections below the built-in tiers, each with a pack name header.

### Mission Pack Discovery

On startup, the loader:
1. Embeds built-in missions from `data/` (compiled in via `include_str!`).
2. Scans `~/.ruutaccess/missions/` for subdirectories containing `pack.toml` + mission files.
3. Validates each file; invalid missions log a warning and are skipped.

Community contributors write mission TOML files — no Rust required.

### Built-in Mission Count

30 built-in missions across 6 tiers (5 per tier), covering the full vim curriculum from first keypress to elite combos.

---

## Section 4: Progression & Gamification

### Ranks

| Rank | XP Required | Flavour |
|---|---|---|
| Script Kiddie | 0 | Burner laptop, borrowed tools |
| Rookie | 2,000 | First successful breach |
| Black Hat | 6,000 | Known in underground forums |
| Grey Hat | 15,000 | Governments are watching |
| White Hat | 30,000 | Corps pay you to break their own systems |
| Elite | 60,000 | Ghost. No one knows your real name. |

Rank promotions trigger a full-screen cinematic: an encrypted incoming message from a new contact, a new mission tier unlocking, and a colour accent shift in the UI theme.

### XP Awards

- Base XP: defined per mission in TOML
- Speed bonus: +20% if completed under `time_par`
- Ghost bonus: +10% if zero hints used
- Hint penalty: −50 XP per hint used (minimum 0)

### Skill Tree

A visual node graph rendered in the TUI. Nodes represent vim skills; edges represent dependencies. Nodes unlock automatically when the player successfully uses that skill in a mission — mastery is demonstrated, not bought.

```
[hjkl] ──► [w b e] ──► [f F t T] ──► [; ,]
                │
                └──► [0 $] ──► [gg G]

[i a o] ──► [I A O] ──► [ciw] ──► [ci" ca{] ──► [full text objects]

[dd yy p] ──► [named registers] ──► [macros q@] ──► [complex combos]

[u Ctrl-r] ──► [. repeat] ──► [count prefix 3w]

[:wq :q!] ──► [:s/find/replace/] ──► [:%s//g]
```

Accessible from the main menu (`[2]`) and from the debrief screen (`t`). The skill tree is the most shareable screen in the game.

### Achievements

| ID | Condition |
|---|---|
| `ghost` | Complete a mission with zero hints |
| `speed_daemon` | Beat par time on 5 missions |
| `one_shot` | Complete a mission in a single compound command |
| `macro_lord` | Use a macro in 3 different missions |
| `deep_cover` | Complete all missions in a pack |
| `no_retreat` | Complete a mission without using `u` (undo) |
| `blind_run` | Complete a mission without opening hints at all |
| `elite_streak` | Complete 5 missions in a row with ghost + speed bonuses |

### Save Format

Saved to `~/.ruutaccess/save.toml`. Human-readable, easy to back up or share.

```toml
[player]
xp = 2760
rank = "rookie"
total_playtime_secs = 3842

[completed]
missions = ["m001_init", "m002_first_breach", "m003_cover_tracks", "m004_kronos_breach"]

[skill_tree]
unlocked = ["hjkl", "i_a_o", "dd_yy_p", "w_b_e", "ciw", "undo"]

[achievements]
earned = ["ghost", "speed_daemon"]
```

---

## Section 5: TUI Layout & Visual Design

### Colour Palette (Synthwave)

| Role | Hex | Usage |
|---|---|---|
| Background | `#0d0015` | All screen backgrounds |
| Primary accent | `#ff00ff` | Headers, borders, cursor, active elements |
| Secondary accent | `#00ffff` | Labels, section headers, keybind hints |
| Tertiary | `#bd93f9` | Line numbers, dimmed text, secondary info |
| Text body | `#f8f8f2` | Main readable content |
| Pink highlight | `#ff79c6` | Contact names, important values, timers |
| Success | `#50fa7b` | Mission complete, achievements unlocked |
| Danger | `#ff5555` | Fail states, warnings |
| Dim | `#44475a` | Locked items, disabled elements |

### Key Screens

**Main Menu** — centred RUUTACCESS logotype with glow effect, player rank/XP/mission count bar, numbered menu options.

**Mission Board** — scrollable list of missions grouped by tier. Each entry shows mission name, XP reward, par time, and completion status. Community packs appear below built-in tiers with a separator.

**Briefing** — full screen. Top bar with mission name and tier. Incoming message box with contact name and typewriter-rendered text. Objective box below. Vim skills required listed at the bottom. `ENTER to begin` prompt.

**Infiltration (split layout)** — left pane (60%): editor with filename header, line numbers in purple, cursor highlight in magenta, Normal/Insert mode indicator and cursor position in statusbar. Right pane (40%): objective, countdown timer in large pink text, hint panel (collapsed by default, `h` to expand), XP progress bar.

**Exfil** — full screen cinematic with animated disconnect sequence.

**Debrief** — three stat cards (time, XP, hints), achievements strip, skill tree unlocks strip, navigation hints at bottom.

**Skill Tree** — full screen node graph with colour-coded nodes (unlocked = cyan, locked = dim, newly unlocked = magenta glow).

**Achievements** — scrollable grid of achievement cards, earned ones lit up, locked ones dimmed with unlock condition shown.

### Distribution

- **Primary**: `cargo install ruutaccess` (crates.io)
- **Secondary**: Pre-built binaries on GitHub Releases for macOS (x86_64 + aarch64), Linux (x86_64), Windows (x86_64)
- **Homebrew**: `brew install ruutaccess` tap after initial launch
- Zero runtime dependencies — single statically-linked binary

---

## Open Questions

None — all design decisions resolved.
