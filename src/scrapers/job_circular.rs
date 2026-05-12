use scraper::Html;

use crate::html_util::{extract_attr, extract_text};
use crate::http::fetch_html;
use crate::ScrapeError;

#[derive(Debug)]
pub struct JobCircular {
    pub title: Option<String>,
    pub organization: Option<String>,
    pub deadline: Option<String>,
    pub apply_url: Option<String>,
    pub description: Option<String>,
}

/// Generic job-posting selectors; tune per job board / employer site.
pub async fn scrape_job_circular(url: &str) -> Result<JobCircular, ScrapeError> {
    let body = fetch_html(url).await?;
    let document = Html::parse_document(&body);

    let title = extract_text(&document, "h1, .job-title, [itemprop=title], .posting-headline, .title");

    let organization = extract_text(
        &document,
        ".company-name, .employer, [itemprop=hiringOrganization], .org-name, .subtitle",
    );

    let deadline = extract_text(
        &document,
        ".deadline, .closing-date, [data-deadline], time[datetime], .application-deadline",
    );

    let apply_url = extract_attr(&document, "a.apply-now, a[href*='apply'], .application a", "href");

    let description = extract_text(
        &document,
        ".job-description, .description, [itemprop=description], .posting-requirements, article",
    );

    Ok(JobCircular {
        title,
        organization,
        deadline,
        apply_url,
        description,
    })
}
