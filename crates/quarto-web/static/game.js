/**
 * Quarto frontend — game.js
 *
 * Communicates with the Rust/Axum REST API.
 * All rendering state is derived from the canonical GameStateDto returned
 * by the server, making the client stateless and easy to reason about.
 *
 * Module layout:
 *   api        — thin wrappers around fetch() for each endpoint
 *   pieces     — SVG piece renderer (encodes all 4 visual attributes)
 *   render     — DOM updates driven by GameStateDto
 *   screens    — screen navigation
 *   handlers   — user interaction callbacks
 *   log        — game event log helpers
 *   init       — wires everything together on DOMContentLoaded
 */

'use strict';

// ── Configuration ─────────────────────────────────────────────────────────────
const API_BASE = '/api';

// ── State ─────────────────────────────────────────────────────────────────────
let state = null;   // latest GameStateDto from server
let gameId = null;

// ── API layer ─────────────────────────────────────────────────────────────────
const api = {
  async post(path, body) {
    const res = await fetch(API_BASE + path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
    return data;
  },

  async get(path) {
    const res = await fetch(API_BASE + path);
    const data = await res.json();
    if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
    return data;
  },

  createGame:  ()            => api.post('/games', {}),
  getGame:     (id)          => api.get(`/games/${id}`),
  choosePiece: (id, bits)    => api.post('/games/choose', { game_id: id, piece_bits: bits }),
  placePiece:  (id, row, col) => api.post('/games/place',  { game_id: id, row, col }),
};

// ── Piece SVG renderer ────────────────────────────────────────────────────────
/**
 * Top-down piece renderer. All 4 attributes are encoded visually:
 *
 *   shape  → ROUND (circle) vs SQUARE (rounded rect)
 *   color  → LIGHT (cream #e8dfc8) vs DARK (brown #4a3a28)
 *   top    → HOLLOW (open ring/square drawn inside) vs SOLID (filled disc/square)
 *   size   → TALL (crown strip at top) vs SHORT (no crown strip)
 *
 * IMPORTANT: No SVG <filter> or <defs> are used — filter IDs collide when
 * multiple SVGs share the same DOM document, causing all board pieces to look
 * identical. This renderer uses only plain shapes so every piece is correct
 * regardless of how many are rendered simultaneously.
 */
const pieces = {
  /**
   * Build an SVG string for a piece. viewBox is always 48x52.
   * @param {number} bits - piece bitmask 0..15
   * @returns {string} raw SVG markup
   */
  svg(bits) {
    const tall   = (bits & 0x8) !== 0;
    const light  = (bits & 0x4) !== 0;
    const round  = (bits & 0x2) !== 0;
    const hollow = (bits & 0x1) !== 0;

    // ── Colour palette ───────────────────────────────────────────────────────
    const bodyFill   = light ? '#e8dfc8' : '#4a3a28';
    const bodyStroke = light ? '#a09070' : '#2a1e14';
    const crownFill  = light ? '#f4edd8' : '#5a4a38';  // slightly lighter top face
    const innerFill  = light ? '#c8b890' : '#6a5040';  // solid-top fill
    const holeFill   = light ? '#c0aa80' : '#2e2018';  // hollow ring fill (contrasting)
    const holeStroke = light ? '#907050' : '#8a7060';  // hollow ring stroke

    // ── Layout constants ─────────────────────────────────────────────────────
    const cx = 24;          // horizontal centre
    const crownH = tall ? 8 : 0;  // height of the crown strip (0 = short piece)
    const crownY = 4;       // top of crown strip
    const bodyY  = crownY + crownH;  // top of main body
    const bodyR  = round ? 18 : 18;  // radius / half-width of body
    const bodyBottom = 44;  // bottom of body (constant — short pieces just start lower)

    let out = `<svg viewBox="0 0 48 52" xmlns="http://www.w3.org/2000/svg">`;

    if (round) {
      // ── Round piece ──────────────────────────────────────────────────────

      // Crown: flattened ellipse on top (only for tall pieces)
      if (tall) {
        out += `<ellipse cx="${cx}" cy="${crownY}" rx="${bodyR}" ry="5"
          fill="${crownFill}" stroke="${bodyStroke}" stroke-width="1.5"/>`;
      }

      // Body: circle representing the top-down view of the cylinder
      const bodyCY = (bodyY + bodyBottom) / 2;
      const bodyCR = (bodyBottom - bodyY) / 2;
      out += `<circle cx="${cx}" cy="${bodyCY}" r="${bodyCR}"
        fill="${bodyFill}" stroke="${bodyStroke}" stroke-width="1.5"/>`;

      // Connect crown to body (side walls, two vertical lines)
      if (tall) {
        out += `<line x1="${cx - bodyR}" y1="${crownY}" x2="${cx - bodyCR}" y2="${bodyCY - bodyCR}"
          stroke="${bodyStroke}" stroke-width="1.5"/>`;
        out += `<line x1="${cx + bodyR}" y1="${crownY}" x2="${cx + bodyCR}" y2="${bodyCY - bodyCR}"
          stroke="${bodyStroke}" stroke-width="1.5"/>`;
      }

      // Top indicator — drawn on the top face (the circle)
      if (hollow) {
        // Hollow: open ring inside the circle
        out += `<circle cx="${cx}" cy="${bodyCY}" r="${bodyCR * 0.48}"
          fill="${holeFill}" stroke="${holeStroke}" stroke-width="2"/>`;
        out += `<circle cx="${cx}" cy="${bodyCY}" r="${bodyCR * 0.22}"
          fill="${bodyFill}" stroke="${holeStroke}" stroke-width="1"/>`;
      } else {
        // Solid: filled disc inside the circle
        out += `<circle cx="${cx}" cy="${bodyCY}" r="${bodyCR * 0.42}"
          fill="${innerFill}" stroke="${bodyStroke}" stroke-width="1.2"/>`;
      }

    } else {
      // ── Square piece ─────────────────────────────────────────────────────
      const hw = 18;   // half-width of square body
      const bx = cx - hw;
      const bw = hw * 2;
      const bodyCY = (bodyY + bodyBottom) / 2;
      const bh = bodyBottom - bodyY;
      const rr = 4;   // corner radius of body rect

      // Crown: wider rectangle on top (only for tall pieces)
      if (tall) {
        out += `<rect x="${bx}" y="${crownY}" width="${bw}" height="${crownH + 2}"
          rx="${rr}" fill="${crownFill}" stroke="${bodyStroke}" stroke-width="1.5"/>`;
      }

      // Body
      out += `<rect x="${bx}" y="${bodyY}" width="${bw}" height="${bh}"
        rx="${rr}" fill="${bodyFill}" stroke="${bodyStroke}" stroke-width="1.5"/>`;

      // Top indicator
      const iw = bw * 0.5;   // inner indicator width
      const ih = bh * 0.5;   // inner indicator height
      const ix = cx - iw / 2;
      const iy = bodyCY - ih / 2;

      if (hollow) {
        // Hollow: open square ring (outer rect + inner filled rect to create hole illusion)
        out += `<rect x="${ix}" y="${iy}" width="${iw}" height="${ih}"
          rx="2" fill="${holeFill}" stroke="${holeStroke}" stroke-width="2"/>`;
        out += `<rect x="${ix + iw*0.28}" y="${iy + ih*0.28}" width="${iw*0.44}" height="${ih*0.44}"
          rx="1" fill="${bodyFill}" stroke="${holeStroke}" stroke-width="1"/>`;
      } else {
        // Solid: filled square
        out += `<rect x="${ix}" y="${iy}" width="${iw}" height="${ih}"
          rx="2" fill="${innerFill}" stroke="${bodyStroke}" stroke-width="1.2"/>`;
      }
    }

    out += `</svg>`;
    return out;
  },

  /** Create a div.pool-piece element for the piece pool. */
  poolEl(piece, selectable) {
    const el = document.createElement('div');
    el.className = 'pool-piece' + (selectable ? ' selectable' : '');
    el.dataset.bits = piece.bits;
    el.title = `${piece.code} — ${piece.size}, ${piece.color}, ${piece.shape}, ${piece.top}`;
    el.innerHTML = pieces.svg(piece.bits);
    return el;
  },

  /** Create a div element for a piece placed in a board cell. */
  boardEl(cellData) {
    const el = document.createElement('div');
    el.className = 'piece-slot';
    // Use piece_bits (the raw bitmask) — NOT piece_code which is just a string
    el.innerHTML = pieces.svg(cellData.piece_bits);
    return el;
  },

  /** Create a standalone piece element (for previews on start screen). */
  previewEl(bits) {
    const el = document.createElement('div');
    el.style.width = '100%';
    el.style.height = '100%';
    el.innerHTML = pieces.svg(bits);
    return el;
  },
};

// ── Render layer ──────────────────────────────────────────────────────────────
const render = {
  /** Full re-render from a fresh GameStateDto. */
  update(s) {
    state = s;
    render.board(s);
    render.pool(s);
    render.status(s);
    render.hand(s);
    if (s.outcome) render.showOutcome(s);
  },

  board(s) {
    const boardEl = document.getElementById('board');
    // Determine which cells are part of the winning line
    const winningPositions = render.winningPositions(s.winning_line);

    boardEl.querySelectorAll('.board-cell').forEach(cell => {
      const row = parseInt(cell.dataset.row);
      const col = parseInt(cell.dataset.col);
      const cellData = s.board.find(c => c.row === row && c.col === col);
      const isWinCell = winningPositions.some(p => p[0] === row && p[1] === col);

      // Clear old piece
      cell.innerHTML = '';
      cell.className = 'board-cell';
      if (isWinCell) cell.classList.add('winning');

      if (cellData && cellData.piece_bits !== null && cellData.piece_bits !== undefined) {
        cell.appendChild(pieces.boardEl(cellData));
        cell.classList.remove('placeable');
      } else if (s.phase === 'place_piece' && !s.outcome) {
        cell.classList.add('placeable');
        cell.onclick = () => handlers.placeAt(row, col);
      } else {
        cell.onclick = null;
      }
    });
  },

  pool(s) {
    const poolEl = document.getElementById('piece-pool');
    poolEl.innerHTML = '';
    const canChoose = s.phase === 'choose_piece' && !s.outcome;

    s.pool.forEach(piece => {
      const el = pieces.poolEl(piece, canChoose);
      if (canChoose) {
        el.onclick = () => handlers.choosePiece(piece.bits);
      }
      poolEl.appendChild(el);
    });

    document.getElementById('pool-count').textContent = `(${s.pool.length})`;
  },

  status(s) {
    const playerLabel = document.getElementById('player-label');
    const actionLabel = document.getElementById('action-label');
    const indicator   = document.getElementById('player-indicator');

    if (s.outcome) {
      playerLabel.textContent = '';
      actionLabel.textContent = '';
      indicator.className = 'player-indicator';
      return;
    }

    const pName = s.current_player === 'One' ? 'Player 1' : 'Player 2';
    playerLabel.textContent = pName;
    indicator.className = 'player-indicator ' + (s.current_player === 'One' ? 'player-p1' : 'player-p2');
    actionLabel.textContent = s.phase === 'choose_piece'
      ? 'Choose a piece for your opponent'
      : 'Place the piece on the board';
  },

  hand(s) {
    const handEl = document.getElementById('hand-display');
    handEl.innerHTML = '';
    if (s.piece_in_hand) {
      const wrapper = document.createElement('div');
      wrapper.className = 'hand-piece';
      wrapper.innerHTML = pieces.svg(s.piece_in_hand.bits);
      const label = document.createElement('div');
      label.style.cssText = 'font-size:0.6rem;color:var(--muted);text-align:center;margin-top:3px;';
      label.textContent = s.piece_in_hand.code;
      handEl.style.flexDirection = 'column';
      handEl.appendChild(wrapper);
      handEl.appendChild(label);
    } else {
      handEl.style.flexDirection = '';
      handEl.innerHTML = '<div class="hand-empty-hint">—</div>';
    }
  },

  showOutcome(s) {
    const overlay  = document.getElementById('overlay');
    const title    = document.getElementById('overlay-title');
    const subtitle = document.getElementById('overlay-subtitle');
    const icon     = document.getElementById('overlay-icon');

    if (s.outcome.type === 'win') {
      const winner = s.outcome.winner === 'One' ? 'Player 1' : 'Player 2';
      icon.textContent   = '♛';
      title.textContent  = `${winner} Wins!`;
      subtitle.textContent = `A winning line of 4 was completed.`;
    } else {
      icon.textContent   = '🤝';
      title.textContent  = 'Draw!';
      subtitle.textContent = 'All 16 pieces placed with no winner.';
    }

    overlay.classList.remove('hidden');
  },

  /** Given a winning line index (0-9), return the 4 [row,col] positions. */
  winningPositions(lineIndex) {
    if (lineIndex === null || lineIndex === undefined) return [];
    if (lineIndex < 4) {
      // Row
      const r = lineIndex;
      return [[r,0],[r,1],[r,2],[r,3]];
    } else if (lineIndex < 8) {
      // Col
      const c = lineIndex - 4;
      return [[0,c],[1,c],[2,c],[3,c]];
    } else if (lineIndex === 8) {
      // Main diagonal
      return [[0,0],[1,1],[2,2],[3,3]];
    } else {
      // Anti diagonal
      return [[0,3],[1,2],[2,1],[3,0]];
    }
  },
};

// ── Screen navigation ─────────────────────────────────────────────────────────
const screens = {
  show(id) {
    document.querySelectorAll('.screen').forEach(s => s.classList.remove('active'));
    document.getElementById(id).classList.add('active');
  },
};

// ── Log helpers ───────────────────────────────────────────────────────────────
const gamelog = {
  add(msg, type = '') {
    const ul = document.getElementById('game-log');
    const li = document.createElement('li');
    if (type) li.className = `log-${type}`;
    li.textContent = msg;
    ul.insertBefore(li, ul.firstChild);
  },
  clear() {
    document.getElementById('game-log').innerHTML = '';
  },
};

// ── Handlers ──────────────────────────────────────────────────────────────────
const handlers = {
  async newGame() {
    try {
      const s = await api.createGame();
      gameId = s.game_id;
      gamelog.clear();
      gamelog.add('Game started', 'system');
      document.getElementById('overlay').classList.add('hidden');
      screens.show('screen-game');
      render.update(s);
      buildBoardCells();
      render.board(s);
    } catch (e) {
      alert('Failed to start game: ' + e.message);
    }
  },

  async choosePiece(bits) {
    if (!gameId) return;
    try {
      const s = await api.choosePiece(gameId, bits);
      const pName = state.current_player === 'One' ? 'P1' : 'P2';
      const code = state.pool.find(p => p.bits === bits)?.code || bits;
      gamelog.add(`${pName} chose piece ${code}`, state.current_player === 'One' ? 'p1' : 'p2');
      render.update(s);
    } catch (e) {
      alert(e.message);
    }
  },

  async placeAt(row, col) {
    if (!gameId) return;
    try {
      const handCode = state.piece_in_hand?.code || '?';
      const s = await api.placePiece(gameId, row, col);
      const pName = state.current_player === 'One' ? 'P1' : 'P2';
      gamelog.add(`${pName} placed ${handCode} at (${row},${col})`, state.current_player === 'One' ? 'p1' : 'p2');
      if (s.outcome) {
        if (s.outcome.type === 'win') {
          gamelog.add(`${pName} wins! 🏆`, 'system');
        } else {
          gamelog.add('Draw — all pieces placed.', 'system');
        }
      }
      render.update(s);
    } catch (e) {
      alert(e.message);
    }
  },
};

// ── Board cell construction ───────────────────────────────────────────────────
function buildBoardCells() {
  const boardEl = document.getElementById('board');
  boardEl.innerHTML = '';
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      const cell = document.createElement('div');
      cell.className = 'board-cell';
      cell.dataset.row = r;
      cell.dataset.col = c;
      boardEl.appendChild(cell);
    }
  }
}

// ── Preview pieces on start screen ───────────────────────────────────────────
function renderPreviews() {
  // Start screen hero row: any element with data-bits gets a piece rendered into it
  document.querySelectorAll('[data-bits]').forEach(el => {
    const bits = parseInt(el.dataset.bits, 10);
    el.innerHTML = pieces.svg(bits);
  });

  // Attribute legend in rules screen: each .attr-row has exactly 2 .preview-piece elements
  // Row order: Size, Color, Shape, Top
  const legendPairs = [
    [0b1111, 0b0111],  // Size:   Tall vs Short (both light, round, hollow)
    [0b1111, 0b1011],  // Color:  Light vs Dark (both tall, round, hollow)
    [0b1111, 0b1101],  // Shape:  Round vs Square (both tall, light, hollow)
    [0b1111, 0b1110],  // Top:    Hollow vs Solid (both tall, light, round)
  ];
  document.querySelectorAll('.attr-row').forEach((row, i) => {
    const pair = legendPairs[i];
    if (!pair) return;
    row.querySelectorAll('.preview-piece').forEach((el, j) => {
      el.innerHTML = pieces.svg(pair[j]);
    });
  });
}

// ── Init ──────────────────────────────────────────────────────────────────────
document.addEventListener('DOMContentLoaded', () => {
  renderPreviews();

  // Button wiring
  document.getElementById('btn-new-game').onclick    = handlers.newGame;
  document.getElementById('btn-restart').onclick     = handlers.newGame;
  document.getElementById('btn-overlay-new').onclick = handlers.newGame;
  document.getElementById('btn-overlay-menu').onclick = () => {
    document.getElementById('overlay').classList.add('hidden');
    screens.show('screen-start');
  };
  document.getElementById('btn-rules').onclick = () => screens.show('screen-rules');
  document.getElementById('btn-rules-back').onclick = () => screens.show('screen-start');

  screens.show('screen-start');
  buildBoardCells();
});
