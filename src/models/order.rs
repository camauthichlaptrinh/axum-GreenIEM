use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Shipping,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub product_id: ObjectId,
    pub name: String,
    pub price: i64,
    pub qty: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerInfo {
    pub name: String,
    pub phone: String,
    pub address: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub items: Vec<OrderItem>,
    pub customer: CustomerInfo,
    pub status: OrderStatus,
    pub total: i64,
    #[serde(with = "crate::models::datetime_serde")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "crate::models::datetime_serde")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct OrderItemDto {
    pub product_id: String,
    pub name: String,
    pub price: i64,
    pub qty: i32,
}

#[derive(Debug, Serialize)]
pub struct OrderDto {
    pub id: String,
    pub items: Vec<OrderItemDto>,
    pub customer: CustomerInfo,
    pub status: OrderStatus,
    pub total: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Order> for OrderDto {
    fn from(o: Order) -> Self {
        Self {
            id: o.id.map(|x| x.to_hex()).unwrap_or_default(),
            items: o
                .items
                .into_iter()
                .map(|i| OrderItemDto {
                    product_id: i.product_id.to_hex(),
                    name: i.name,
                    price: i.price,
                    qty: i.qty,
                })
                .collect(),
            customer: o.customer,
            status: o.status,
            total: o.total,
            created_at: o.created_at,
            updated_at: o.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderItemRequest {
    pub product_id: String,
    pub qty: i32,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub items: Vec<CreateOrderItemRequest>,
    pub customer: CustomerInfo,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: OrderStatus,
}
