use serde::{Serialize, Deserialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Weapon {
    pub id: i64,
    pub name: String,
    pub r#type: String,
    pub manufacturer: String,
    pub caliber: String,
    pub image: String,
    pub description: String,  
}

#[derive(Deserialize)]
pub struct CreateWeapon {
    pub name: String,
    pub r#type: String,
    pub manufacturer: String,
    pub caliber: String,
    pub image: String,
    pub description: String,
}

