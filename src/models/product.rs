use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Iem,
    Dongle,
    Amplifier,
    Bookshelf,
    Accessory,
}

impl Category {
    pub fn from_str_loose(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "iem" => Some(Category::Iem),
            "dongle" => Some(Category::Dongle),
            "amplifier" | "amp" => Some(Category::Amplifier),
            "bookshelf" | "loa" | "loa_bookshelf" | "speaker" => Some(Category::Bookshelf),
            "accessory" | "accessories" | "phu_kien" | "phukien" => Some(Category::Accessory),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub slug: String,
    pub category: Category,
    pub description: String,
    pub price: i64,
    #[serde(default)]
    pub image_urls: Vec<String>,
    pub stock: i32,
    pub active: bool,
    #[serde(with = "crate::models::datetime_serde")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "crate::models::datetime_serde")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct ProductDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub category: Category,
    pub description: String,
    pub price: i64,
    pub image_urls: Vec<String>,
    pub image_url: String,
    pub stock: i32,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Product> for ProductDto {
    fn from(p: Product) -> Self {
        let image_url = p.image_urls.first().cloned().unwrap_or_default();
        Self {
            id: p.id.map(|o| o.to_hex()).unwrap_or_default(),
            name: p.name,
            slug: p.slug,
            category: p.category,
            description: p.description,
            price: p.price,
            image_urls: p.image_urls,
            image_url,
            stock: p.stock,
            active: p.active,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub category: Category,
    pub description: String,
    pub price: i64,
    #[serde(default)]
    pub image_urls: Vec<String>,
    pub stock: i32,
    #[serde(default = "default_true")]
    pub active: bool,
}

impl CreateProductRequest {
    pub fn resolved_image_urls(&self) -> Vec<String> {
        self.image_urls
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub category: Option<Category>,
    pub description: Option<String>,
    pub price: Option<i64>,
    pub image_urls: Option<Vec<String>>,
    pub stock: Option<i32>,
    pub active: Option<bool>,
}

pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for c in name.chars() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() { "san-pham".into() } else { out }
}
