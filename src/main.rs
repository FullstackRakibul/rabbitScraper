mod scraper;
mod utils;

use std::io::{self, Write};

#[tokio::main]
async fn main() {
    println!("🦊 Welcome to RabbitScraper — The E-Commerce Product Extractor 🛍️");

    print!("Enter product URL: ");
    io::stdout().flush().unwrap();

    let mut url = String::new();
    io::stdin().read_line(&mut url).unwrap();
    let url = url.trim();

    match scraper::scrape_product(url).await {
        Ok(info) => {
            println!("\n✅ Product Details:");
            println!("🪪 Name: {:?}", info.name.unwrap_or_else(|| "N/A".into()));
            println!("💬 Short Description: {:?}", info.short_description.unwrap_or_else(|| "N/A".into()));
            println!("📖 Full Description: {:?}", info.full_description.unwrap_or_else(|| "N/A".into()));
            println!("💰 Price: {:?}", info.price.unwrap_or_else(|| "N/A".into()));
            println!("⭐ Rating: {:?}", info.rating.unwrap_or_else(|| "N/A".into()));
            println!("🖼️ Image URL: {:?}", info.image_url.unwrap_or_else(|| "N/A".into()));
        }
        Err(e) => eprintln!("❌ Error: {}", e),
    }
}
