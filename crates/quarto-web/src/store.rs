/// In-memory session store for active Quarto games.
///
/// Maps game IDs (UUIDs) to `GameState` instances.
/// Wrapped in `Arc<Mutex<>>` for shared access across Axum handlers.
///
/// In a production deployment this could be replaced with Redis or a
/// database — the handler code would not need to change.
use quarto_core::GameState;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type GameId = String;

/// Thread-safe shared store.
pub type SharedStore = Arc<Store>;

pub struct Store {
    games: Mutex<HashMap<GameId, GameState>>,
}

impl Store {
    pub fn new() -> SharedStore {
        Arc::new(Store {
            games: Mutex::new(HashMap::new()),
        })
    }

    /// Insert a new game and return its ID.
    pub fn insert(&self, id: GameId, state: GameState) {
        let mut games = self.games.lock().expect("store lock poisoned");
        games.insert(id, state);
    }

    /// Apply a mutation to a game by ID.
    ///
    /// Returns `None` if the game does not exist.
    /// Returns `Some(Err(_))` if the mutation itself returned an error.
    pub fn mutate<F, E>(&self, id: &str, f: F) -> Option<Result<(), E>>
    where
        F: FnOnce(&mut GameState) -> Result<(), E>,
    {
        let mut games = self.games.lock().expect("store lock poisoned");
        let state = games.get_mut(id)?;
        Some(f(state))
    }

    /// Clone the game state for read-only responses.
    pub fn get(&self, id: &str) -> Option<GameState> {
        let games = self.games.lock().expect("store lock poisoned");
        games.get(id).cloned()
    }

    /// Remove a game from the store.
    pub fn remove(&self, id: &str) -> bool {
        let mut games = self.games.lock().expect("store lock poisoned");
        games.remove(id).is_some()
    }

    /// Return the number of active games (useful for health checks / metrics).
    pub fn game_count(&self) -> usize {
        let games = self.games.lock().expect("store lock poisoned");
        games.len()
    }
}
