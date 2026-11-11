use crate::{parse_url, ParseError, Url};

/// WHATWG-inspired default.
pub const MAX_REDIRECTS: usize = 20;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RedirectResponse {
    pub status: u16,
    pub location: String,
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum RedirectError {
    #[error("too many redirects (max {MAX_REDIRECTS})")]
    TooManyRedirects,
    #[error("redirect loop detected")]
    Loop,
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error("missing Location header on redirect")]
    MissingLocation,
    #[error("non-redirect status {0}")]
    NotRedirect(u16),
}

/// Resolves `Location` relative to `base` (minimal).
pub fn resolve_location(base: &Url, location: &str) -> Result<Url, ParseError> {
    let loc = location.trim();
    if loc.starts_with("http://") || loc.starts_with("https://") {
        return parse_url(loc);
    }
    if loc.starts_with('/') {
        return parse_url(&format!("{}://{}{}", scheme_str(base), base.host, loc));
    }
    parse_url(&format!("{}://{}/{}", scheme_str(base), base.host, loc))
}

fn scheme_str(url: &Url) -> &'static str {
    use crate::Scheme;
    match url.scheme {
        Scheme::Http => "http",
        Scheme::Https => "https",
    }
}

pub fn follow_redirects<F>(start_url: &str, mut fetch: F) -> Result<Url, RedirectError>
where
    F: FnMut(&Url) -> Result<RedirectResponse, RedirectError>,
{
    let mut current = parse_url(start_url)?;
    let mut seen: Vec<String> = vec![current.to_string()];

    for _ in 0..MAX_REDIRECTS {
        let resp = fetch(&current)?;
        if !(300..400).contains(&resp.status) {
            if resp.status == 200 {
                return Ok(current);
            }
            return Err(RedirectError::NotRedirect(resp.status));
        }
        if resp.location.is_empty() {
            return Err(RedirectError::MissingLocation);
        }
        current = resolve_location(&current, &resp.location)?;
        let key = current.to_string();
        if seen.contains(&key) {
            return Err(RedirectError::Loop);
        }
        seen.push(key);
    }
    Err(RedirectError::TooManyRedirects)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;

    #[test]
    fn follows_single_redirect() {
        let final_url = follow_redirects("https://example.com/", |url| {
            if url.path == "/" {
                Ok(RedirectResponse {
                    status: 302,
                    location: "https://example.com/landing".into(),
                })
            } else {
                Ok(RedirectResponse {
                    status: 200,
                    location: String::new(),
                })
            }
        })
        .unwrap();
        assert_eq!(final_url.path, "/landing");
        assert_eq!(final_url.scheme, Scheme::Https);
    }

    #[test]
    fn detects_redirect_loop() {
        let err = follow_redirects("https://example.com/", |_| {
            Ok(RedirectResponse {
                status: 302,
                location: "https://example.com/".into(),
            })
        })
        .unwrap_err();
        assert_eq!(err, RedirectError::Loop);
    }

    #[test]
    fn rejects_excessive_redirects() {
        let mut n = 0;
        let err = follow_redirects("https://example.com/", |_| {
            n += 1;
            Ok(RedirectResponse {
                status: 302,
                location: format!("https://example.com/r{n}"),
            })
        })
        .unwrap_err();
        assert_eq!(err, RedirectError::TooManyRedirects);
    }
}
