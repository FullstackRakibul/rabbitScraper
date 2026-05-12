use scraper::Html;

use crate::html_util::{extract_attr, extract_text};
use crate::http::fetch_html;
use crate::ScrapeError;

#[derive(Debug)]
pub struct ProductInfo {
    pub name: Option<String>,
    pub short_description: Option<String>,
    pub full_description: Option<String>,
    pub price: Option<String>,
    pub rating: Option<String>,
    pub image_url: Option<String>,
}

pub async fn scrape_product(url: &str) -> Result<ProductInfo, ScrapeError> {
    let body = fetch_html(url).await?;
    let document = Html::parse_document(&body);

    let name = extract_text(&document, "h1, .product-title, .product_name, .title, #productTitle");

    let short_description = extract_text(
        &document,
        ".short-description, .product-short-desc, .description-short, .product-summary",
    );

    let full_description = extract_text(
        &document,
        ".product-description, #product-description, .desc, .woocommerce-product-details__short-description",
    );

    let price = extract_text(
        &document,
        ".price, .product-price, .woocommerce-Price-amount, #priceblock_ourprice, .a-price .a-offscreen",
    );

    let rating = extract_text(
        &document,
        ".rating, .product-rating, .star-rating, .review-stars, #acrPopover span.a-icon-alt",
    );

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
