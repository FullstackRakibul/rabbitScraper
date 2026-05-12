use scraper::Html;

use crate::html_util::{extract_attr, extract_text};
use crate::http::fetch_html;
use crate::ScrapeError;

#[derive(Debug)]
pub struct CvDetails {
    pub full_name: Option<String>,
    pub headline: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub skills: Option<String>,
    pub experience_summary: Option<String>,
}

/// Generic CV / profile page selectors; tune per portfolio or resume host.
pub async fn scrape_cv(url: &str) -> Result<CvDetails, ScrapeError> {
    let body = fetch_html(url).await?;
    let document = Html::parse_document(&body);

    let full_name = extract_text(&document, "h1, .name, [itemprop=name], .profile-name, .cv-name");

    let headline = extract_text(&document, ".headline, .title, .subtitle, [itemprop=jobTitle], .tagline");

    let email = extract_attr(&document, "a[href^='mailto:']", "href").map(|h| h.trim_start_matches("mailto:").to_string());

    let phone = extract_text(&document, ".phone, [itemprop=telephone], a[href^='tel:']");

    let skills = extract_text(&document, ".skills, #skills, [data-section=skills], .skill-list");

    let experience_summary = extract_text(
        &document,
        ".experience, #experience, .work-history, [data-section=experience], .employment",
    );

    Ok(CvDetails {
        full_name,
        headline,
        email,
        phone,
        skills,
        experience_summary,
    })
}
