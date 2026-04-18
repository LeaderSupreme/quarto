/// Axum HTTP route handlers.
///
/// Each handler is a thin layer that:
///   1. Deserializes the request DTO
///   2. Delegates to the game store / core logic
///   3. Serializes the response DTO
///
/// No game logic lives here — that belongs in `quarto-core`.
use crate::api::{
    CellDto, ChoosePieceRequest, ErrorDto, GameStateDto, PieceDto, PlacePieceRequest,
};
use crate::store::SharedStore;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use log::{info, warn};
use quarto_core::{
    board::Position,
    moves::{ChooseAction, PlaceAction},
    GameState, Piece,
};
use uuid::Uuid;

// ── POST /api/games ───────────────────────────────────────────────────────────

/// Create a new game session. Returns the initial game state and a game ID.
pub async fn create_game(State(store): State<SharedStore>) -> impl IntoResponse {
    let id = Uuid::new_v4().to_string();
    let state = GameState::new();
    info!("Creating new game with id={}", id);
    store.insert(id.clone(), state);
    let dto = build_dto(&store.get(&id).unwrap(), &id);
    (StatusCode::CREATED, Json(dto))
}

// ── GET /api/games/:id ────────────────────────────────────────────────────────

/// Fetch the current state of a game.
pub async fn get_game(
    Path(id): Path<String>,
    State(store): State<SharedStore>,
) -> impl IntoResponse {
    match store.get(&id) {
        Some(state) => Ok(Json(build_dto(&state, &id))),
        None => Err(not_found(&id)),
    }
}

// ── POST /api/games/:id/choose ────────────────────────────────────────────────

/// Current player chooses a piece from the pool for their opponent.
pub async fn choose_piece(
    State(store): State<SharedStore>,
    Json(req): Json<ChoosePieceRequest>,
) -> impl IntoResponse {
    if req.piece_bits > 15 {
        return Err(bad_request("piece_bits must be in range 0..=15"));
    }

    let action = ChooseAction {
        piece: Piece::from_bits(req.piece_bits),
    };

    let result = store.mutate(&req.game_id, |state| state.choose_piece(action));

    match result {
        None => Err(not_found(&req.game_id)),
        Some(Err(e)) => {
            warn!("choose_piece error for game {}: {}", req.game_id, e);
            Err(bad_request(&e.to_string()))
        }
        Some(Ok(())) => {
            let state = store.get(&req.game_id).unwrap();
            Ok(Json(build_dto(&state, &req.game_id)))
        }
    }
}

// ── POST /api/games/:id/place ─────────────────────────────────────────────────

/// Current player places the piece in hand onto the board.
pub async fn place_piece(
    State(store): State<SharedStore>,
    Json(req): Json<PlacePieceRequest>,
) -> impl IntoResponse {
    if !Position::is_valid(req.row, req.col) {
        return Err(bad_request("row and col must be in range 0..=3"));
    }

    let position = Position::new(req.row, req.col);

    // We need the piece that is currently in hand — read it from the store.
    let piece_in_hand = match store.get(&req.game_id) {
        None => return Err(not_found(&req.game_id)),
        Some(state) => match state.piece_in_hand {
            Some(p) => p,
            None => return Err(bad_request("no piece in hand to place")),
        },
    };

    let action = PlaceAction {
        position,
        piece: piece_in_hand,
    };

    let result = store.mutate(&req.game_id, |state| state.place_piece(action));

    match result {
        None => Err(not_found(&req.game_id)),
        Some(Err(e)) => {
            warn!("place_piece error for game {}: {}", req.game_id, e);
            Err(bad_request(&e.to_string()))
        }
        Some(Ok(())) => {
            let state = store.get(&req.game_id).unwrap();
            Ok(Json(build_dto(&state, &req.game_id)))
        }
    }
}

// ── DELETE /api/games/:id ─────────────────────────────────────────────────────

/// Remove a game session.
pub async fn delete_game(
    Path(id): Path<String>,
    State(store): State<SharedStore>,
) -> impl IntoResponse {
    if store.remove(&id) {
        info!("Deleted game {}", id);
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

// ── GET /api/health ───────────────────────────────────────────────────────────

pub async fn health(State(store): State<SharedStore>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "active_games": store.game_count(),
    }))
}

// ── DTO builder ───────────────────────────────────────────────────────────────

fn build_dto(state: &GameState, id: &str) -> GameStateDto {
    let board = (0..4)
        .flat_map(|row| {
            (0..4).map(move |col| {
                let pos = Position::new(row, col);
                let piece = state.board.get(pos);
                CellDto {
                    row,
                    col,
                    piece_bits: piece.map(|p| p.bits()),
                    piece_code: piece.map(|p| p.code()),
                }
            })
        })
        .collect();

    let pool = state
        .available_pieces()
        .into_iter()
        .map(PieceDto::from_piece)
        .collect();

    let turn_number = state.board.piece_count();

    GameStateDto {
        game_id: id.to_string(),
        board,
        pool,
        piece_in_hand: state.piece_in_hand.map(PieceDto::from_piece),
        current_player: state.current_player.into(),
        phase: state.phase.into(),
        outcome: state.outcome.map(Into::into),
        winning_line: state.winning_line,
        turn_number,
    }
}

// ── Error helpers ─────────────────────────────────────────────────────────────

fn not_found(id: &str) -> (StatusCode, Json<ErrorDto>) {
    (
        StatusCode::NOT_FOUND,
        Json(ErrorDto {
            error: format!("game '{}' not found", id),
        }),
    )
}

fn bad_request(msg: &str) -> (StatusCode, Json<ErrorDto>) {
    (
        StatusCode::BAD_REQUEST,
        Json(ErrorDto {
            error: msg.to_string(),
        }),
    )
}
