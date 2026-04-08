use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use tokio::time::{Duration, sleep};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{CreateItem, Item},
    state::AppState,
};

const SIMULATED_DELAY_MS: u64 = 1_200;

// GET /health
pub async fn health() -> &'static str {
    "ok"
}

// GET /items  — returns all items
pub async fn list_items(State(state): State<AppState>) -> Result<Json<Vec<Item>>, AppError> {
    sleep(Duration::from_millis(SIMULATED_DELAY_MS)).await;

    let store = state.store.read().map_err(|_| AppError::Internal)?;
    let items: Vec<Item> = store.items.values().cloned().collect();
    Ok(Json(items))
}

// POST /items  — create a new item
pub async fn create_item(
    State(state): State<AppState>,
    Json(payload): Json<CreateItem>,
) -> Result<(StatusCode, Json<Item>), AppError> {
    sleep(Duration::from_millis(SIMULATED_DELAY_MS)).await;

    if payload.name.trim().is_empty() {
        return Err(AppError::BadRequest("name must not be empty".into()));
    }

    let item = Item {
        id: Uuid::new_v4(),
        name: payload.name,
    };

    let mut store = state.store.write().map_err(|_| AppError::Internal)?;
    store.items.insert(item.id, item.clone());

    Ok((StatusCode::CREATED, Json(item)))
}

// GET /items/:id  — fetch a single item
pub async fn get_item(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Item>, AppError> {
    let store = state.store.read().map_err(|_| AppError::Internal)?;
    store
        .items
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(AppError::NotFound)
}
