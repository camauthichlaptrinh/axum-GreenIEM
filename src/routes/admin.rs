use axum::{
    Json,
    extract::{Path, State},
};
use chrono::Utc;
use futures_util::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use mongodb::options::ReturnDocument;

use crate::auth::middleware::AuthAdmin;
use crate::error::{AppError, AppResult};
use crate::models::{
    CreateProductRequest, Order, OrderDto, Product, ProductDto, UpdateOrderStatusRequest,
    UpdateProductRequest, slugify,
};
use crate::state::AppState;

fn products(state: &AppState) -> mongodb::Collection<Product> {
    state.db.collection("products")
}

fn orders(state: &AppState) -> mongodb::Collection<Order> {
    state.db.collection("orders")
}

pub async fn list_products(
    _admin: AuthAdmin,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ProductDto>>> {
    let cursor = products(&state)
        .find(doc! {})
        .sort(doc! { "created_at": -1 })
        .await?;
    let list: Vec<Product> = cursor.try_collect().await?;
    Ok(Json(list.into_iter().map(ProductDto::from).collect()))
}

pub async fn create_product(
    _admin: AuthAdmin,
    State(state): State<AppState>,
    Json(body): Json<CreateProductRequest>,
) -> AppResult<Json<ProductDto>> {
    if body.name.trim().is_empty() {
        return Err(AppError::BadRequest("Tên sản phẩm bắt buộc".into()));
    }
    if body.price < 0 {
        return Err(AppError::BadRequest("Giá không hợp lệ".into()));
    }

    let image_urls = body.resolved_image_urls();
    if image_urls.is_empty() {
        return Err(AppError::BadRequest(
            "Cần ít nhất 1 URL ảnh (khuyến nghị 3 tấm)".into(),
        ));
    }

    let base_slug = slugify(&body.name);
    let mut slug = base_slug.clone();
    let mut n = 1u32;
    while products(&state)
        .find_one(doc! { "slug": &slug })
        .await?
        .is_some()
    {
        n += 1;
        slug = format!("{base_slug}-{n}");
    }

    let now = Utc::now();
    let product = Product {
        id: None,
        name: body.name.trim().to_string(),
        slug,
        category: body.category,
        description: body.description,
        price: body.price,
        image_urls,
        stock: body.stock,
        active: body.active,
        created_at: now,
        updated_at: now,
    };

    let result = products(&state).insert_one(&product).await?;
    let mut saved = product;
    saved.id = result.inserted_id.as_object_id();
    Ok(Json(ProductDto::from(saved)))
}

pub async fn update_product(
    _admin: AuthAdmin,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateProductRequest>,
) -> AppResult<Json<ProductDto>> {
    let oid =
        ObjectId::parse_str(&id).map_err(|_| AppError::BadRequest("id không hợp lệ".into()))?;

    let mut set = doc! {
        "updated_at": Utc::now().to_rfc3339()
    };
    if let Some(name) = body.name {
        set.insert("name", name);
    }
    if let Some(category) = body.category {
        set.insert("category", mongodb::bson::to_bson(&category)?);
    }
    if let Some(description) = body.description {
        set.insert("description", description);
    }
    if let Some(price) = body.price {
        set.insert("price", price);
    }
    if let Some(urls) = body.image_urls {
        let cleaned: Vec<String> = urls
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if cleaned.is_empty() {
            return Err(AppError::BadRequest("Cần ít nhất 1 URL ảnh".into()));
        }
        set.insert("image_urls", mongodb::bson::to_bson(&cleaned)?);
    }
    if let Some(stock) = body.stock {
        set.insert("stock", stock);
    }
    if let Some(active) = body.active {
        set.insert("active", active);
    }

    let updated = products(&state)
        .find_one_and_update(doc! { "_id": oid }, doc! { "$set": set })
        .return_document(ReturnDocument::After)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy sản phẩm".into()))?;
    Ok(Json(ProductDto::from(updated)))
}

pub async fn delete_product(
    _admin: AuthAdmin,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let oid =
        ObjectId::parse_str(&id).map_err(|_| AppError::BadRequest("id không hợp lệ".into()))?;
    let res = products(&state).delete_one(doc! { "_id": oid }).await?;
    if res.deleted_count == 0 {
        return Err(AppError::NotFound("Không tìm thấy sản phẩm".into()));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_orders(
    _admin: AuthAdmin,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<OrderDto>>> {
    let cursor = orders(&state)
        .find(doc! {})
        .sort(doc! { "created_at": -1 })
        .await?;
    let list: Vec<Order> = cursor.try_collect().await?;
    Ok(Json(list.into_iter().map(OrderDto::from).collect()))
}

pub async fn update_order_status(
    _admin: AuthAdmin,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateOrderStatusRequest>,
) -> AppResult<Json<OrderDto>> {
    let oid =
        ObjectId::parse_str(&id).map_err(|_| AppError::BadRequest("id không hợp lệ".into()))?;

    let updated = orders(&state)
        .find_one_and_update(
            doc! { "_id": oid },
            doc! {
                "$set": {
                    "status": mongodb::bson::to_bson(&body.status)?,
                    "updated_at": Utc::now().to_rfc3339(),
                }
            },
        )
        .return_document(ReturnDocument::After)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy đơn hàng".into()))?;
    Ok(Json(OrderDto::from(updated)))
}
