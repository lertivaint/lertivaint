//! Policy + network integration (Faz 1.3). Keeps `lertiva-net` free of `lertiva-policy` in lib.

use lertiva_net::{
    parse_url, HttpClient, HttpMethod, HttpRequest, HttpResponse, MockHttpClient, NetError,
    ResourceKind, Scheme,
};
use lertiva_policy::{
    mixed_content_decision, production_connect_allowed, MixedContentDecision, SitePolicy,
    SubresourceKind, TransportSecurity,
};

fn scheme_transport(scheme: Scheme) -> TransportSecurity {
    match scheme {
        Scheme::Https => TransportSecurity::Secure,
        Scheme::Http => TransportSecurity::Insecure,
    }
}

fn resource_kind(kind: ResourceKind) -> SubresourceKind {
    match kind {
        ResourceKind::Script => SubresourceKind::Script,
        ResourceKind::Stylesheet => SubresourceKind::Stylesheet,
        ResourceKind::Image => SubresourceKind::Image,
        ResourceKind::Xhr => SubresourceKind::Xhr,
        ResourceKind::Document => SubresourceKind::Xhr,
    }
}

struct PolicyGatedClient<'a, C: HttpClient> {
    page: TransportSecurity,
    inner: &'a C,
}

impl<C: HttpClient> HttpClient for PolicyGatedClient<'_, C> {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, NetError> {
        let sub = scheme_transport(request.url.scheme);
        let decision = mixed_content_decision(self.page, sub, resource_kind(request.resource_kind));
        if decision == MixedContentDecision::Block {
            return Err(NetError::PolicyBlocked);
        }
        self.inner.send(request)
    }
}

#[test]
fn blocks_http_script_on_https_page() {
    let mut http = MockHttpClient::new();
    http.insert(
        "http://evil.example/app.js",
        HttpResponse {
            status: 200,
            body: vec![],
        },
    )
    .unwrap();

    let gated = PolicyGatedClient {
        page: TransportSecurity::Secure,
        inner: &http,
    };

    let req = HttpRequest {
        method: HttpMethod::Get,
        url: parse_url("http://evil.example/app.js").unwrap(),
        resource_kind: ResourceKind::Script,
    };

    assert_eq!(gated.send(&req).unwrap_err(), NetError::PolicyBlocked);
}

#[test]
fn allows_https_image_on_https_page() {
    let mut http = MockHttpClient::new();
    http.insert(
        "https://cdn.example/logo.png",
        HttpResponse {
            status: 200,
            body: b"PNG".to_vec(),
        },
    )
    .unwrap();

    let gated = PolicyGatedClient {
        page: TransportSecurity::Secure,
        inner: &http,
    };

    let req = HttpRequest {
        method: HttpMethod::Get,
        url: parse_url("https://cdn.example/logo.png").unwrap(),
        resource_kind: ResourceKind::Image,
    };

    let resp = gated.send(&req).unwrap();
    assert_eq!(resp.status, 200);
}

#[test]
fn allows_passive_http_image_on_https_page() {
    let mut http = MockHttpClient::new();
    http.insert(
        "http://legacy.example/pixel.gif",
        HttpResponse {
            status: 200,
            body: vec![0x47, 0x49, 0x46],
        },
    )
    .unwrap();

    let gated = PolicyGatedClient {
        page: TransportSecurity::Secure,
        inner: &http,
    };

    let req = HttpRequest {
        method: HttpMethod::Get,
        url: parse_url("http://legacy.example/pixel.gif").unwrap(),
        resource_kind: ResourceKind::Image,
    };

    assert!(gated.send(&req).is_ok());
}

#[test]
fn production_path_strict_site_policy_and_mixed_content() {
    let site = SitePolicy::default();
    assert!(site.site_isolation);
    assert!(site.csp.blocks_inline_script());
    assert!(lertiva_policy::c1_policy_depth_competitor_gate());

    let gated = PolicyGatedClient {
        page: TransportSecurity::Secure,
        inner: &MockHttpClient::new(),
    };

    let https = parse_url("https://api.example/data").unwrap();
    assert!(production_connect_allowed(
        &site.csp,
        https.scheme == Scheme::Https
    ));

    let http_api = parse_url("http://api.example/data").unwrap();
    assert!(!production_connect_allowed(
        &site.csp,
        http_api.scheme == Scheme::Https
    ));

    let script = HttpRequest {
        method: HttpMethod::Get,
        url: parse_url("http://evil.example/inject.js").unwrap(),
        resource_kind: ResourceKind::Script,
    };
    assert_eq!(gated.send(&script).unwrap_err(), NetError::PolicyBlocked);

    let xhr = HttpRequest {
        method: HttpMethod::Get,
        url: parse_url("http://api.example/xhr").unwrap(),
        resource_kind: ResourceKind::Xhr,
    };
    assert_eq!(gated.send(&xhr).unwrap_err(), NetError::PolicyBlocked);
}
