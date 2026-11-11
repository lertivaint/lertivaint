//! Shared paging for large Arc graphs and Zip catalogs.

use std::env;

const DEFAULT_LIMIT: usize = 64;
const MAX_LIMIT: usize = 256;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageRequest {
    pub offset: usize,
    pub limit: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PageMeta {
    pub offset: usize,
    pub limit: usize,
    pub total: usize,
    pub returned: usize,
}

impl PageMeta {
    pub fn new(offset: usize, limit: usize, total: usize, returned: usize) -> Self {
        Self {
            offset,
            limit,
            total,
            returned,
        }
    }
}

pub fn default_limit(env_key: &str) -> usize {
    env::var(env_key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_LIMIT)
        .clamp(1, MAX_LIMIT)
}

/// Parse `offset` / `limit` from a `lertiva://` or HTTP query substring.
pub fn parse_page_query(query: Option<&str>) -> PageRequest {
    let mut offset = 0usize;
    let mut limit = None::<usize>;
    if let Some(q) = query {
        for part in q.split('&') {
            let mut kv = part.splitn(2, '=');
            let Some(key) = kv.next() else {
                continue;
            };
            let val = kv.next().unwrap_or("");
            match key {
                "offset" => offset = val.parse().unwrap_or(0),
                "limit" => limit = Some(val.parse().unwrap_or(DEFAULT_LIMIT)),
                _ => {}
            }
        }
    }
    let limit = limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    PageRequest { offset, limit }
}

pub fn slice_page<T: Clone>(items: &[T], page: PageRequest) -> (Vec<T>, PageMeta) {
    let total = items.len();
    let offset = page.offset.min(total);
    let end = page.offset.saturating_add(page.limit).min(total);
    let slice = items[offset..end].to_vec();
    let meta = PageMeta::new(offset, page.limit, total, slice.len());
    (slice, meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_offset_limit() {
        let p = parse_page_query(Some("offset=10&limit=5"));
        assert_eq!(p.offset, 10);
        assert_eq!(p.limit, 5);
    }

    #[test]
    fn slices_with_meta() {
        let data: Vec<u32> = (0..10).collect();
        let (page, meta) = slice_page(
            &data,
            PageRequest {
                offset: 8,
                limit: 4,
            },
        );
        assert_eq!(page, vec![8, 9]);
        assert_eq!(meta.total, 10);
        assert_eq!(meta.returned, 2);
    }
}
