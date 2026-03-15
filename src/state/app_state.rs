use sqlx::PgPool;
use jsonwebtoken::{EncodingKey, DecodingKey};



pub struct AppState {
    pub db: PgPool,
    pub encoding_key: EncodingKey,
    pub decoding_key: DecodingKey,
}

impl AppState {
    pub async fn new() -> anyhow::Result<Self> {
        let db = PgPool::connect(&std::env::var("DATABASE_URL")?).await?;

        let secret = std::env::var("JWT_SECRET")?;

        let encoding_key = EncodingKey::from_secret(secret.as_bytes());
        let decoding_key = DecodingKey::from_secret(secret.as_bytes());

        Ok(Self{db, encoding_key, decoding_key})
    }
}