use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::Redirect,
};

use crate::{
    error::AppError,
    links::{
        models::{CreateLink, Link},
        service,
    },
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateLink>,
) -> Result<(StatusCode, Json<Link>), AppError> {
    let link = service::create_link(&state, input)?;

    Ok((StatusCode::CREATED, Json(link)))
}

pub async fn list(State(state): State<AppState>) -> Json<Vec<Link>> {
    let links = service::all_links(&state);
    Json(links)
}

pub async fn get_stats(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<Link>, AppError> {
    let link = service::stats(&state, &code)?;
    Ok(Json(link))
}

pub async fn delete_link(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<StatusCode, AppError> {
    service::delete(&state, &code)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn redirect(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Redirect, AppError> {
    let url = service::redirect(&state, &code)?;
    Ok(Redirect::temporary(&url))
}
