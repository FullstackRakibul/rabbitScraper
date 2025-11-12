use reqwest::Client;
use scraper::Html;
use std::error::Error;

use crate::utils::{extract_attr, extract_text};

#[derive(Debug)]
pub struct ProductInfo {
    pub name: Option<String>,
    pub short_description: Option<String>,
    pub full_description: Option<String>,
    pub price: Option<String>,
    pub rating: Option<String>,
    pub image_url: Option<String>,
}

pub async fn scrape_product(url: &str) -> Result<ProductInfo, Box<dyn Error>> {
    let client = Client::new();
    let response = client.get(url).send().await?;

    if !response.status().is_success() {
        return Err(format!("Failed to fetch page: {}", response.status()).into());
    }

    let body = response.text().await?;
    let document = Html::parse_document(&body);

    // === Product Name ===
    let name = extract_text(&document, "h1, .product-title, .product_name, .title, #productTitle");

    // === Short Description ===
    let short_description = extract_text(&document, ".short-description, .product-short-desc, .description-short, .product-summary");

    // === Full Description ===
    let full_description = extract_text(&document, ".product-description, #product-description, .desc, .woocommerce-product-details__short-description");

    // === Price ===
    let price = extract_text(&document, ".price, .product-price, .woocommerce-Price-amount, #priceblock_ourprice, .a-price .a-offscreen");

    // === Rating ===
    let rating = extract_text(&document, ".rating, .product-rating, .star-rating, .review-stars, #acrPopover span.a-icon-alt");

    // === Image ===
    let image_url = extract_attr(
        &document,
        "img.product-main-image, img#landingImage, img.primary, img.wp-post-image, img.attachment-shop_single, .product-image img",
        "src",
    );

    Ok(ProductInfo {
        name,
        short_description,
        full_description,
        price,
        rating,
        image_url,
    })
}
