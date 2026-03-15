use serde::{Deserialize};

#[derive(Deserialize)]
pub struct PromoteRequest {
    pub user_id: i64,
}
