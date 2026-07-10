use crate::config::Config;
use mongodb::{Client, Database};

pub async fn connect(config: &Config) -> Result<Database, mongodb::error::Error> {
    let client = Client::with_uri_str(&config.mongodb_uri).await?;
    let db = client.database(&config.database_name);
    // Ping to fail fast if credentials/network are wrong instead of failing on the first request.
    db.run_command(mongodb::bson::doc! { "ping": 1 }).await?;
    Ok(db)
}
