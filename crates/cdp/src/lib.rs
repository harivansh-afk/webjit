//! Chrome DevTools Protocol, reusable page sessions and bounded process HTTP.
mod browser;
pub mod budget;
mod connection;
mod discovery;
mod page;
pub mod recording;
pub mod transport;
pub use browser::{Browser, TargetInfo};
pub use connection::{Connection, Event};
pub use page::Page;
pub fn navigation_url(url: &str) -> String {
    let url = url.trim();
    if url.starts_with("//") {
        return format!("https:{url}");
    }
    let scheme = url.split_once(':').is_some_and(|(prefix, rest)| {
        !prefix.is_empty()
            && prefix.starts_with(|c: char| c.is_ascii_alphabetic())
            && prefix
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(&c))
            && !prefix.contains('.')
            && !(rest
                .split('/')
                .next()
                .is_some_and(|port| !port.is_empty() && port.bytes().all(|c| c.is_ascii_digit())))
    });
    if url.contains("://") || scheme {
        url.to_owned()
    } else {
        format!("https://{url}")
    }
}

#[cfg(test)]
mod tests;
