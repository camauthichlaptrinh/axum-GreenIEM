use axum::{
    Json,
    extract::{ConnectInfo, Path, Query, State},
    http::HeaderMap,
};
use futures_util::TryStreamExt;
use mongodb::bson::doc;
use serde::Deserialize;
use std::net::SocketAddr;

use crate::error::{AppError, AppResult};
use crate::models::{Category, Product, ProductDto};
use crate::routes::captcha::ensure_captcha;
use crate::routes::client_ip;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub category: Option<String>,
}

fn products(state: &AppState) -> mongodb::Collection<Product> {
    state.db.collection("products")
}

pub async fn list_public(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Vec<ProductDto>>> {
    let ip = client_ip(&headers, Some(&ConnectInfo(addr)));
    ensure_captcha(&state, &headers, &ip).await?;

    let mut filter = doc! { "active": true };
    if let Some(cat) = q.category.as_deref() {
        if let Some(c) = Category::from_str_loose(cat) {
            filter.insert("category", mongodb::bson::to_bson(&c)?);
        }
    }

    let cursor = products(&state)
        .find(filter)
        .sort(doc! { "created_at": -1 })
        .await?;
    let list: Vec<Product> = cursor.try_collect().await?;
    Ok(Json(list.into_iter().map(ProductDto::from).collect()))
}

pub async fn get_by_slug(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Path(slug): Path<String>,
) -> AppResult<Json<ProductDto>> {
    let ip = client_ip(&headers, Some(&ConnectInfo(addr)));
    ensure_captcha(&state, &headers, &ip).await?;

    let product = products(&state)
        .find_one(doc! { "slug": &slug, "active": true })
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy sản phẩm".into()))?;
    Ok(Json(ProductDto::from(product)))
}
