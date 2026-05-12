//! RabbitScraper — modular HTML scrapers.

use std::fmt;

pub mod http;
pub mod html_util;
pub mod scrapers;

/// Errors from HTTP fetch or scraper logic.
#[derive(Debug)]
pub enum ScrapeError {
    Request(reqwest::Error),
    HttpStatus { status: u16, url: String },
    Message(String),
}

impl fmt::Display for ScrapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScrapeError::Request(e) => write!(f, "HTTP request failed: {e}"),
            ScrapeError::HttpStatus { status, url } => {
                write!(f, "Failed to fetch page ({status}): {url}")
            }
            ScrapeError::Message(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for ScrapeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ScrapeError::Request(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for ScrapeError {
    fn from(value: reqwest::Error) -> Self {
        ScrapeError::Request(value)
    }
}
