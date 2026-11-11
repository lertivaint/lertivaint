use crate::{guard, routes};
use tiny_http::Server;

/// HTTP listener settings shared by mock and production binaries.
#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub bind: String,
    pub port: String,
    pub log_prefix: &'static str,
}

impl ServerConfig {
    pub fn addr(&self) -> String {
        format!("{}:{}", self.bind, self.port)
    }

    pub fn public_base(&self) -> String {
        if self.bind == "0.0.0.0" || self.bind == "::" {
            format!("http://127.0.0.1:{}", self.port)
        } else {
            format!("http://{}", self.addr())
        }
    }
}

pub fn serve(config: &ServerConfig) {
    let server = Server::http(config.addr()).expect("bind integration HTTP server");
    eprintln!("[{}] listening on {}", config.log_prefix, config.addr());
    eprintln!(
        "[{}] export LERTIVAINT_ZIP_SERVICE_URL={}",
        config.log_prefix,
        config.public_base()
    );
    eprintln!(
        "[{}] export LERTIVAINT_ARC_SERVICE_URL={}",
        config.log_prefix,
        config.public_base()
    );
    eprintln!(
        "[{}] export LERTIVAINT_PAGE_SERVICE_URL={}",
        config.log_prefix,
        config.public_base()
    );
    loop {
        let request = match server.recv() {
            Ok(r) => r,
            Err(_) => continue,
        };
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
