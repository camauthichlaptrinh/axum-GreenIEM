use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::HeaderMap,
};
use chrono::Utc;
use mongodb::bson::{doc, oid::ObjectId};
use std::net::SocketAddr;

use crate::error::{AppError, AppResult};
use crate::models::{CreateOrderRequest, Order, OrderDto, OrderItem, OrderStatus, Product};
use crate::routes::captcha::ensure_captcha;
use crate::routes::client_ip;
use crate::state::AppState;

pub async fn create_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<CreateOrderRequest>,
) -> AppResult<Json<OrderDto>> {
    let ip = client_ip(&headers, Some(&ConnectInfo(addr)));
    ensure_captcha(&state, &headers, &ip).await?;

    if body.items.is_empty() {
        return Err(AppError::BadRequest("Giỏ hàng trống".into()));
    }
    if body.customer.name.trim().is_empty()
        || body.customer.phone.trim().is_empty()
        || body.customer.address.trim().is_empty()
    {
        return Err(AppError::BadRequest(
            "Vui lòng điền đầy đủ tên, SĐT và địa chỉ".into(),
        ));
    }

    let products: mongodb::Collection<Product> = state.db.collection("products");
    let mut order_items = Vec::new();
    let mut total: i64 = 0;

    for item in &body.items {
        if item.qty <= 0 {
            return Err(AppError::BadRequest("Số lượng không hợp lệ".into()));
        }
        let oid = ObjectId::parse_str(&item.product_id)
            .map_err(|_| AppError::BadRequest("product_id không hợp lệ".into()))?;
        let product = products
            .find_one(doc! { "_id": oid, "active": true })
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Sản phẩm {} không tồn tại", item.product_id))
            })?;

        if product.stock < item.qty {
            return Err(AppError::BadRequest(format!(
                "Sản phẩm {} không đủ hàng",
                product.name
            )));
        }

        let line = product.price * item.qty as i64;
        total += line;
        order_items.push(OrderItem {
            product_id: oid,
            name: product.name,
            price: product.price,
            qty: item.qty,
        });
    }

    let now = Utc::now();
    let order = Order {
        id: None,
        items: order_items,
        customer: body.customer,
        status: OrderStatus::Pending,
        total,
        created_at: now,
        updated_at: now,
    };

    let col: mongodb::Collection<Order> = state.db.collection("orders");
    let result = col.insert_one(&order).await?;
    let mut saved = order;
    saved.id = result.inserted_id.as_object_id();

    for item in &saved.items {
        let _ = products
            .update_one(
                doc! { "_id": item.product_id },
                doc! { "$inc": { "stock": -item.qty } },
            )
            .await;
    }

    Ok(Json(OrderDto::from(saved)))
}
