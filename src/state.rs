use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::links::models::Link;

#[derive(Clone)]
pub struct AppState {
    pub links: Arc<Mutex<HashMap<String, Link>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            links: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
