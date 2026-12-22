# BanglaKey

A lightweight, zero-dependency, blazing-fast **Avro Phonetic** Bangla keyboard for Windows, written in pure Rust with a **Mini Local AI** prediction engine and **closed-loop self-learning**.

## Features

- **Avro Phonetic Engine**: Context-sensitive vowels & kars, automatic conjuncts (hasanta `্`), `y`-phala, `w`-phala, `r`-phala/reph, `kSh`/`kkh` (`ক্ষ`), `jNG` (`জ্ঞ`), `t`` (`ৎ`), `ng` (`ং`), `^` (`ঁ`), `:` (`ঃ`), `$` (`৳`), `.` (`।`), `..` (`.`), and Bengali numerals (`০`–`৯`).
- **Easy Instant Switching**:
  - Press **`Ctrl + Space`** or **`F12`**, or **left-click** the system tray icon (`অ` green badge for Bangla, `A` slate badge for English).
  - Sleek non-intrusive OSD toast (`বাংলা • Avro` / `English • EN`) that never steals window focus.
- **Built-in Autocorrect**: Automatically corrects common phonetic spellings (e.g., `thik` → `ঠিক`, `dhonnobad` → `ধন্যবাদ`, `valobasha` → `ভালোবাসা`, `hothat` → `হঠাৎ`). Toggleable from the tray menu.
- **Mini Local AI & Suggestion Box**:
  - **3,232+ Bengali words & phrases** with precomputed phonetic skeletons for sub-millisecond fuzzy & prefix matching.
  - **Context-Aware Next-Word Prediction**: Uses built-in Bengali bigrams plus your personal **unigram, bigram, and trigram** models.
  - **Adaptive Vocabulary Discovery**: Automatically learns new Bengali words and custom Roman spellings as you type.
  - **Closed-Loop Self-Learning**: Reinforces accepted predictions, demotes overridden Top-1 candidates, and learns from `Backspace`/`Esc` self-corrections—persisted 100% offline to `%LOCALAPPDATA%\BanglaKey\ai_memory.tsv`.
  - **Caret-Tracking & Draggable**: Follows your text cursor across Win32, MSAA, and UI Automation apps (Chrome, Edge, VS Code, Notepad, etc.), stays clamped inside the active monitor's visible work area, and can be dragged by its header (double-click header to snap back to cursor).
- **Tiny Footprint**: Single ~450 KB standalone `.exe`, ~10 MB RAM, zero external DLLs or runtime dependencies.

## Shortcuts & Controls

| Action | Shortcut / Control |
| --- | --- |
| Switch Bangla ↔ English | `Ctrl + Space`, `F12`, or Left-click tray icon |
| Navigate Suggestions | `↑` / `↓` |
| Accept Selected Suggestion | `Tab` or Mouse Click |
| Commit & Continue | `Space` or `Enter` |
| Drag Suggestion Box | Drag the `Mini AI` header bar |
| Snap Back to Text Cursor | Double-click the `Mini AI` header bar |
| Settings Menu | Right-click the system tray icon |

## Building from Source

Requires Rust (`cargo` / `rustc`) on Windows:

```powershell
cargo test
cargo build --release
```

The standalone binary is produced at `target\release\banglakey.exe`.

## Project Structure

- `src/main.rs` — Windows low-level keyboard/mouse hooks, tray switcher, OSD toast, and Suggestion Box UI.
- `src/avro.rs` — Avro Phonetic converter, minimal UTF-16 diffing, and autocorrect dictionary.
- `src/local_ai.rs` — Mini Local AI engine (phonetic skeletons, bigram/trigram context, adaptive & closed-loop learning).
- `src/bengali_lexicon.tsv` — Embedded 3,232-entry Bengali frequency lexicon.
- `src/win32.rs` — Zero-dependency Win32, GDI, MSAA, and UI Automation FFI bindings.
