use scraper::Html;

use crate::html_util::{extract_attr, extract_text};
use crate::http::fetch_html;
use crate::ScrapeError;

#[derive(Debug)]
pub struct AdmissionInfo {
    pub university: Option<String>,
    pub program: Option<String>,
    pub intake: Option<String>,
    pub application_deadline: Option<String>,
    pub exam_date: Option<String>,
    pub notice_url: Option<String>,
}

/// Generic admission-notice selectors; tune per university site.
pub async fn scrape_admission(url: &str) -> Result<AdmissionInfo, ScrapeError> {
    let body = fetch_html(url).await?;
    let document = Html::parse_document(&body);

    let university = extract_text(&document, "h1, .university-name, .institution, .site-title");

    let program = extract_text(&document, ".program, .course-name, .degree, h2.program");

    let intake = extract_text(&document, ".intake, .session, .semester, [data-intake]");

    let application_deadline = extract_text(
        &document,
        ".application-deadline, .deadline, .last-date, time[datetime], .important-dates",
    );

    let exam_date = extract_text(&document, ".exam-date, .admission-test, .entrance-exam, .test-date");

    let notice_url = extract_attr(&document, "a.notice, a.pdf-notice, a[href$='.pdf']", "href");

    Ok(AdmissionInfo {
        university,
        program,
        intake,
        application_deadline,
        exam_date,
        notice_url,
    })
}
