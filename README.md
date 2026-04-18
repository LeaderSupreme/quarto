# Quarto — Rust Edition

A fully playable two-player implementation of the board game **Quarto** built in Rust, with a REST API backend and a vanilla-JS web frontend.

---

## Project structure

```txt
quarto/
├── Cargo.toml                     # Workspace root
└── crates/
    ├── quarto-core/               # Pure game logic — no I/O, no web deps
    │   └── src/
    │       ├── lib.rs             # Re-exports
    │       ├── piece.rs           # Piece type: 4 binary attributes, bitmask encoding
    │       ├── board.rs           # 4×4 board, cell access, line extraction
    │       ├── win.rs             # Bitwise win detection across all 10 lines
    │       ├── moves.rs           # Move/action types and legal move generation
    │       └── game.rs            # Game state machine (phase, turn, outcome)
    └── quarto-web/                # HTTP server + frontend
        └── src/
            ├── main.rs            # Axum server, routing, middleware
            ├── handlers.rs        # Route handlers (thin DTO ↔ core adapters)
            ├── store.rs           # In-memory Arc<Mutex<HashMap>> session store
            └── api/
                └── mod.rs         # Request/response DTOs and conversions
        └── static/
            ├── index.html         # Game UI
            ├── style.css          # Dark-themed styles, piece CSS
            └── game.js            # Frontend: API calls, SVG piece rendering, log
```

---

## Prerequisites

- Rust 1.95.0 (stable) — [install via rustup](https://rustup.rs)
- No other dependencies: everything is managed by Cargo

---

## Running the game

```bash
# 1. Clone / enter the project
cd quarto

# 2. Build and run the server
cargo run -p quarto-web

# 3. Open your browser
open http://localhost:3000
```

Set `RUST_LOG=debug` for verbose output:

```bash
RUST_LOG=debug cargo run -p quarto-web
```

Change host/port:

```bash
QUARTO_HOST=0.0.0.0 QUARTO_PORT=8080 cargo run -p quarto-web
```

---

## Running the tests

```bash
# All tests (core + web)
cargo test

# Core logic only
cargo test -p quarto-core

# Verbose output
cargo test -- --nocapture
```

---

## REST API reference

All routes are under `/api`.

| Method   | Path                | Body                              | Description                        |
|----------|---------------------|-----------------------------------|------------------------------------|
| `POST`   | `/games`            | —                                 | Create a new game, returns state   |
| `GET`    | `/games/{id}`       | —                                 | Get current game state             |
| `POST`   | `/games/choose`     | `{ game_id, piece_bits }`         | Choose a piece (0-15) for opponent |
| `POST`   | `/games/place`      | `{ game_id, row, col }`           | Place the piece in hand            |
| `DELETE` | `/games/{id}`       | —                                 | Delete a game session              |
| `GET`    | `/health`           | —                                 | Server health + active game count  |

### GameStateDto shape

```json
{
  "game_id": "uuid-string",
  "board": [{ "row": 0, "col": 0, "piece_bits": null, "piece_code": null }],
  "pool": [{ "bits": 7, "code": "SLRH", "size": "short", "color": "light", "shape": "round", "top": "hollow" }],
  "piece_in_hand": null,
  "current_player": "One",
  "phase": "choose_piece",
  "outcome": null,
  "winning_line": null,
  "turn_number": 0
}
```

`phase` is `"choose_piece"` or `"place_piece"`.  
`outcome` is `null`, `{ "type": "win", "winner": "One" }`, or `{ "type": "draw" }`.  
`winning_line` is an integer 0-9: rows 0-3, cols 4-7, main diagonal 8, anti-diagonal 9.

---

## Piece encoding

Each piece is encoded as a 4-bit mask (`u8` in range 0-15):

| Bit | Attribute | 1      | 0      |
|-----|-----------|--------|--------|
| 3   | Size      | Tall   | Short  |
| 2   | Color     | Light  | Dark   |
| 1   | Shape     | Round  | Square |
| 0   | Top       | Hollow | Solid  |

This compact representation is designed for efficient bot search: win detection is a simple bitwise AND across a line of 4 pieces.

---

## Adding a bot (future work)

`quarto-core` is the sole dependency for bot implementation.  
The bot-relevant surface:

```rust
use quarto_core::{GameState, Phase};
use quarto_core::moves::{legal_placements, legal_choices};
use quarto_core::win::is_win;

// Enumerate all legal moves from a state:
let placements = legal_placements(state.piece_in_hand.unwrap(), &state.board.empty_positions());
let choices    = legal_choices(&state.available_pieces());
```

Planned: `crates/quarto-bot/` with a Monte Carlo tree search and alpha-beta pruning engine, pluggable via a `BotStrategy` trait.

---

## Design principles

- **Small files, single responsibility** — each module has one job
- **Pure core** — `quarto-core` has zero I/O or web deps, is trivially testable
- **Structured logging** — `log` + `env_logger`, controlled via `RUST_LOG`
- **Type-safe errors** — `thiserror` enums, never `.unwrap()` in handler paths
- **DTO separation** — API types live in `api/mod.rs`, decoupled from domain types
