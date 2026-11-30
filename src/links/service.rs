use axum::http::StatusCode;
use uuid::Uuid;

use crate::{
    links::models::{CreateLink, Link},
    state::AppState,
};

// funciton that return random string of length 6
fn rand_string() -> String {
    let rng = Uuid::new_v4().to_string();
    let short_code = &rng[0..6];
    short_code.to_string()
}

pub fn create_link(state: &AppState, create_link: CreateLink) -> Result<Link, StatusCode> {
    let mut all_links = state.links.lock().unwrap();

    let code = create_link.alias.unwrap_or_else(rand_string);

    if all_links.contains_key(&code) {
        return Err(StatusCode::CONFLICT);
    }

    let new_link = Link {
        code: code.clone(),
        url: create_link.url,
        clicks: 0,
    };

    all_links.insert(code, new_link.clone());

    Ok(new_link)
}

pub fn all_links(state: &AppState) -> Vec<Link> {
    let all_links = state.links.lock().unwrap();
    all_links.values().cloned().collect()
}

pub fn stats(state: &AppState, code: &str) -> Result<Link, StatusCode> {
    let all_links = state.links.lock().unwrap();
    all_links.get(code).cloned().ok_or(StatusCode::NOT_FOUND)
}

pub fn delete(state: &AppState, code: &str) -> Result<(), StatusCode> {
    let mut all_links = state.links.lock().unwrap();
    if all_links.remove(code).is_some() {
        Ok(())
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

pub fn redirect(state: &AppState, code: &str) -> Result<String, StatusCode> {
    let mut all_links = state.links.lock().unwrap();
    if let Some(link) = all_links.get_mut(code) {
        link.clicks += 1;
        Ok(link.url.clone())
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}
