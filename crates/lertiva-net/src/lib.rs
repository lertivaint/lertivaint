//! Network contracts. Real HTTP/TLS in Faz 2+.

mod dns;
mod http;
mod redirect;
mod url;

pub use dns::{DnsResolver, MockDnsResolver};
pub use http::{HttpClient, HttpMethod, HttpRequest, HttpResponse, MockHttpClient, ResourceKind};
pub use redirect::{follow_redirects, RedirectError, RedirectResponse, MAX_REDIRECTS};
pub use url::{
    is_product_downloads_url, is_product_fluidity_url, is_product_history_url,
    is_product_newtab_url, is_product_permissions_url, is_shell_embedded_page_url, parse_url,
    ParseError, Scheme, Url,
};

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum NetError {
    #[error("URL parse: {0}")]
    Parse(#[from] ParseError),
    #[error("no mock HTTP response for {url}")]
    NoMockResponse { url: String },
    #[error("DNS name not found: {host}")]
    DnsNotFound { host: String },
    #[error("blocked by security policy")]
    PolicyBlocked,
}

/// Resolves host then fetches (mock path).
pub fn resolve_and_fetch<C: HttpClient, D: DnsResolver>(
    dns: &D,
    client: &C,
    request: &HttpRequest,
) -> Result<HttpResponse, NetError> {
    let _addrs = dns.resolve(&request.url.host)?;
    client.send(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn mock_dns_then_http() {
        let mut dns = MockDnsResolver::new();
        dns.insert(
            "example.com",
            vec![IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34))],
        );

        let mut http = MockHttpClient::new();
        http.insert(
            "https://example.com/",
            HttpResponse {
                status: 200,
                body: b"ok".to_vec(),
            },
        )
        .unwrap();

        let req = HttpRequest {
            method: HttpMethod::Get,
            url: parse_url("https://example.com/").unwrap(),
            resource_kind: ResourceKind::Document,
        };

        let resp = resolve_and_fetch(&dns, &http, &req).unwrap();
        assert_eq!(resp.status, 200);
    }
}
