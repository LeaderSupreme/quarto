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
 * Render a piece as an inline SVG.
 *
 * Visual encoding:
 *   size  → tall (tall body) vs short (squat body)
 *   color → light (cream fill) vs dark (brown fill)
 *   shape → round (ellipses/cylinders) vs square (rectangles/boxes)
 *   top   → hollow (open hole on top) vs solid (filled cap)
 *
 * All shapes use isometric-ish perspective for a 3-D feel.
 */
const pieces = {
  /**
   * Build SVG markup for a piece given its bits (0..15).
   * @param {number} bits
   * @param {number} size - pixel size (viewBox is always 40x40)
   * @returns {string} raw SVG element string
   */
  svg(bits) {
    const tall   = (bits & 0x8) !== 0;
    const light  = (bits & 0x4) !== 0;
    const round  = (bits & 0x2) !== 0;
    const hollow = (bits & 0x1) !== 0;

    const fill      = light ? '#d4c9a8' : '#5a4a38';
    const stroke    = light ? '#a09070' : '#2a1e14';
    const topFill   = light ? '#e8dfc8' : '#6a5a48';
    const holeFill  = '#1a1410';
    const shadow    = light ? 'rgba(0,0,0,0.25)' : 'rgba(0,0,0,0.45)';

    // Body proportions
    const bodyH  = tall ? 22 : 12;
    const bodyW  = round ? 14 : 14;
    const cx     = 20;
    const baseY  = 36;
    const topY   = baseY - bodyH;
    const rx     = round ? bodyW / 2 : 3; // border-radius for square

    let svg = `<svg viewBox="0 0 40 40" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <filter id="ds${bits}">
      <feDropShadow dx="1" dy="2" stdDeviation="1.5" flood-color="${shadow}"/>
    </filter>
  </defs>`;

    if (round) {
      // ── Round piece: cylinder ─────────────────────────────────────────────
      // Bottom ellipse (base)
      svg += `
  <ellipse cx="${cx}" cy="${baseY}" rx="${bodyW/2}" ry="3.5"
    fill="${stroke}" stroke="${stroke}" stroke-width="0.5"/>`;
      // Body rect with rounded sides using a path
      svg += `
  <rect x="${cx - bodyW/2}" y="${topY}" width="${bodyW}" height="${bodyH}"
    fill="${fill}" stroke="${stroke}" stroke-width="0.8"
    filter="url(#ds${bits})"/>`;
      // Top ellipse
      svg += `
  <ellipse cx="${cx}" cy="${topY}" rx="${bodyW/2}" ry="3.5"
    fill="${topFill}" stroke="${stroke}" stroke-width="0.8"/>`;
      // Hollow indicator: concentric hole on top
      if (hollow) {
        svg += `
  <ellipse cx="${cx}" cy="${topY}" rx="${bodyW/2 - 3}" ry="2"
    fill="${holeFill}" stroke="${stroke}" stroke-width="0.6"/>`;
      }
    } else {
      // ── Square piece: box ─────────────────────────────────────────────────
      const hw = bodyW / 2;
      const depth = 3; // isometric depth on right side
      // Right side face (darker)
      svg += `
  <polygon points="${cx+hw},${topY} ${cx+hw+depth},${topY+depth} ${cx+hw+depth},${baseY+depth} ${cx+hw},${baseY}"
    fill="${stroke}" stroke="${stroke}" stroke-width="0.5"/>`;
      // Bottom face
      svg += `
  <polygon points="${cx-hw},${baseY} ${cx+hw},${baseY} ${cx+hw+depth},${baseY+depth} ${cx-hw+depth},${baseY+depth}"
    fill="${stroke}" stroke="${stroke}" stroke-width="0.5"/>`;
      // Front face
      svg += `
  <rect x="${cx - hw}" y="${topY}" width="${bodyW}" height="${bodyH}"
    rx="${rx}" fill="${fill}" stroke="${stroke}" stroke-width="0.8"
    filter="url(#ds${bits})"/>`;
      // Top face
      svg += `
  <polygon points="${cx-hw},${topY} ${cx+hw},${topY} ${cx+hw+depth},${topY-depth} ${cx-hw+depth},${topY-depth}"
    fill="${topFill}" stroke="${stroke}" stroke-width="0.8"/>`;
      // Hollow: square hole on top face
      if (hollow) {
        const hi = 3;
        svg += `
  <polygon points="${cx-hw+hi},${topY-1} ${cx+hw-hi},${topY-1} ${cx+hw-hi+depth},${topY-depth+1} ${cx-hw+hi+depth},${topY-depth+1}"
    fill="${holeFill}" stroke="${stroke}" stroke-width="0.5"/>`;
      }
    }

    svg += `\n</svg>`;
    return svg;
  },

  /** Create a div.pool-piece element for the piece pool. */
  poolEl(piece, selectable) {
    const el = document.createElement('div');
    el.className = 'pool-piece' + (selectable ? ' selectable' : '');
    el.dataset.bits = piece.bits;
    el.title = piece.code;
    el.innerHTML = pieces.svg(piece.bits);
    return el;
  },

  /** Create a div element for a piece in the hand / board cell. */
  boardEl(piece) {
    const el = document.createElement('div');
    el.className = 'piece-slot';
    el.innerHTML = pieces.svg(piece.bits);
    return el;
  },

  /** Create a standalone piece element (for previews). */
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
      label.style.cssText = 'font-size:0.6rem;color:var(--muted);text-align:center;margin-top:2px;';
      label.textContent = s.piece_in_hand.code;
      handEl.appendChild(wrapper);
      handEl.appendChild(label);
    } else {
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
  const configs = [
    { el: '.preview-piece.tall.light.round.hollow',   bits: 0b1111 },
    { el: '.preview-piece.tall.dark.square.solid',    bits: 0b1000 },
    { el: '.preview-piece.short.light.square.hollow', bits: 0b0101 },
    { el: '.preview-piece.short.dark.round.solid',    bits: 0b0010 },
  ];
  configs.forEach(({ el, bits }) => {
    const node = document.querySelector(el);
    if (node) node.innerHTML = pieces.svg(bits);
  });

  // Attribute legend previews
  const legendMap = [
    ['.attr-row:nth-child(1) .preview-piece:nth-child(2)', 0b1111],
    ['.attr-row:nth-child(1) .preview-piece:nth-child(4)', 0b0111],
    ['.attr-row:nth-child(2) .preview-piece:nth-child(2)', 0b1111],
    ['.attr-row:nth-child(2) .preview-piece:nth-child(4)', 0b1011],
    ['.attr-row:nth-child(3) .preview-piece:nth-child(2)', 0b1111],
    ['.attr-row:nth-child(3) .preview-piece:nth-child(4)', 0b1101],
    ['.attr-row:nth-child(4) .preview-piece:nth-child(2)', 0b1111],
    ['.attr-row:nth-child(4) .preview-piece:nth-child(4)', 0b1110],
  ];
  legendMap.forEach(([sel, bits]) => {
    const node = document.querySelector(sel);
    if (node) node.innerHTML = pieces.svg(bits);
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
