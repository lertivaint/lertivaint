//! Dev HTTP server matching `docs/PRODUCTION_SERVICES.md`.

mod guard;
mod routes;

use std::env;

fn main() {
    let port = env::var("LERTIVAINT_MOCK_SERVER_PORT").unwrap_or_else(|_| "9765".into());
    let bind = env::var("LERTIVAINT_MOCK_SERVER_BIND").unwrap_or_else(|_| "127.0.0.1".into());
    let addr = format!("{bind}:{port}");
    let server = tiny_http::Server::http(&addr).expect("bind mock server");
    let public_base = if bind == "0.0.0.0" || bind == "::" {
        format!("http://127.0.0.1:{port}")
    } else {
        format!("http://{addr}")
    };
    eprintln!("[mock-server] listening on {addr}");
    eprintln!("[mock-server] export LERTIVAINT_ZIP_SERVICE_URL={public_base}");
    eprintln!("[mock-server] export LERTIVAINT_ARC_SERVICE_URL={public_base}");
    eprintln!("[mock-server] export LERTIVAINT_PAGE_SERVICE_URL={public_base}");
    for request in server.incoming_requests() {
        let path = request.url().split('?').next().unwrap_or(request.url());
        let auth = request
            .headers()
            .iter()
            .find(|h| h.field.equiv("Authorization"))
            .map(|h| h.value.as_str());
        let (status, body) = match guard::authorize(path, auth) {
            Some(deny) => deny,
            None => routes::handle(request.url(), request.method().as_str()),
        };
        let header =
            tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
        let response = tiny_http::Response::from_string(body)
            .with_status_code(status)
            .with_header(header);
        let _ = request.respond(response);
    }
}
