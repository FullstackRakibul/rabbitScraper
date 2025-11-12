use scraper::{Html, Selector};

pub fn extract_text(document: &Html, selector_str: &str) -> Option<String> {
    let selector = Selector::parse(selector_str).ok()?;
    let element = document.select(&selector).next()?;
    Some(element.text().collect::<Vec<_>>().join(" ").trim().to_string())
}

pub fn extract_attr(document: &Html, selector_str: &str, attr: &str) -> Option<String> {
    let selector = Selector::parse(selector_str).ok()?;
    let element = document.select(&selector).next()?;
    element.value().attr(attr).map(|s| s.to_string())
}
