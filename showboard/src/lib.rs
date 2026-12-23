//! Panel de sesiones: la cartelera de un archivo JSON, servida por HTTP.

use axum::{Json, Router, extract::State, routing::get};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Una sesión en el panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Showing {
    /// La película.
    pub title: String,
    /// La sala.
    pub hall: u32,
    /// La hora de inicio, "HH:MM".
    pub start: String,
}

/// Lee la cartelera de un JSON.
pub fn parse(json: &str) -> Result<Vec<Showing>, serde_json::Error> {
    serde_json::from_str(json)
}

/// Las rutas: `/health` y `/showings`.
pub fn app(showings: Vec<Showing>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/showings", get(list))
        .with_state(Arc::new(showings))
}

async fn list(State(showings): State<Arc<Vec<Showing>>>) -> Json<Vec<Showing>> {
    Json(showings.as_ref().clone())
}
