//! Dev HTTP server matching `docs/PRODUCTION_SERVICES.md`.

mod routes;

use std::env;

fn main() {
    let port = env::var("LERTIVAINT_MOCK_SERVER_PORT").unwrap_or_else(|_| "9765".into());
    let addr = format!("127.0.0.1:{port}");
    let server = tiny_http::Server::http(&addr).expect("bind mock server");
    eprintln!("[mock-server] http://{addr}");
    eprintln!("[mock-server] export LERTIVAINT_ZIP_SERVICE_URL=http://{addr}");
    eprintln!("[mock-server] export LERTIVAINT_ARC_SERVICE_URL=http://{addr}");
    eprintln!("[mock-server] export LERTIVAINT_PAGE_SERVICE_URL=http://{addr}");
    for request in server.incoming_requests() {
        let (status, body) = routes::handle(request.url(), request.method().as_str());
        let header =
            tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
        let response = tiny_http::Response::from_string(body)
            .with_status_code(status)
            .with_header(header);
        let _ = request.respond(response);
    }
}
