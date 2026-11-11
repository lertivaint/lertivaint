use crate::{NetError, Url};

/// HTTP method subset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HttpMethod {
    Get,
    Head,
}

/// Classifies requests for policy hooks (maps to `lertiva-policy::SubresourceKind` in tests).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceKind {
    Document,
    Script,
    Stylesheet,
    Image,
    Xhr,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub url: Url,
    pub resource_kind: ResourceKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Async-ready boundary: sync MVP for Faz 1.3.
pub trait HttpClient: Send + Sync {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, NetError>;
}

/// In-memory fake transport for tests.
#[derive(Clone, Debug, Default)]
pub struct MockHttpClient {
    responses: std::collections::HashMap<String, HttpResponse>,
}

impl MockHttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, url: &str, response: HttpResponse) -> Result<(), NetError> {
        let parsed = crate::parse_url(url)?;
        self.responses.insert(parsed.to_string(), response);
        Ok(())
    }
}

impl HttpClient for MockHttpClient {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, NetError> {
        let key = request.url.to_string();
        self.responses
            .get(&key)
            .cloned()
            .ok_or(NetError::NoMockResponse { url: key })
    }
}
