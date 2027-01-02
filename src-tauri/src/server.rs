use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::get,
    Json, Router,
};
use serde::Serialize;
use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};
use tokio::{net::TcpListener, sync::oneshot, task::JoinHandle};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ServerStatus {
    Running { port: u16 },
    Unavailable,
}

pub struct Server {
    address: SocketAddr,
    shutdown: oneshot::Sender<()>,
    task: JoinHandle<io::Result<()>>,
}

impl Server {
    pub async fn start() -> io::Result<Self> {
        Self::bind(0).await
    }

    async fn bind(port: u16) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
        let address = listener.local_addr()?;
        let (shutdown, stop) = oneshot::channel();
        let app =
            Router::new()
                .route("/health", get(health))
                .layer(middleware::from_fn_with_state(
                    address,
                    validate_loopback_request,
                ));
        let task = tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = stop.await;
                })
                .await
        });
        Ok(Self {
            address,
            shutdown,
            task,
        })
    }

    pub fn status(&self) -> ServerStatus {
        if self.task.is_finished() {
            ServerStatus::Unavailable
        } else {
            ServerStatus::Running {
                port: self.address.port(),
            }
        }
    }

    pub async fn stop(self) {
        let Self {
            shutdown, mut task, ..
        } = self;
        let _ = shutdown.send(());
        if tokio::time::timeout(Duration::from_secs(2), &mut task)
            .await
            .is_err()
        {
            task.abort();
            let _ = task.await;
        }
    }
}

async fn validate_loopback_request(
    State(address): State<SocketAddr>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let headers = request.headers();
    let expected_host = address.to_string();
    let mut hosts = headers.get_all(header::HOST).iter();
    let host_ok = matches!(
        (hosts.next(), hosts.next()),
        (Some(host), None) if host.to_str().ok() == Some(expected_host.as_str())
    );
    if !host_ok {
        return Err(StatusCode::BAD_REQUEST);
    }

    if headers.contains_key(header::ORIGIN) {
        return Err(StatusCode::FORBIDDEN);
    }

    let mut fetch_sites = headers.get_all("sec-fetch-site").iter();
    match (fetch_sites.next(), fetch_sites.next()) {
        (None, None) => {}
        (Some(site), None) if matches!(site.to_str().ok(), Some("none" | "same-origin")) => {}
        _ => return Err(StatusCode::FORBIDDEN),
    }

    Ok(next.run(request).await)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    #[tokio::test]
    async fn health_is_served_on_a_dynamic_loopback_port_and_stops_with_server() {
        let server = Server::start().await.unwrap();
        let ServerStatus::Running { port } = server.status() else {
            panic!("server did not start");
        };
        assert_ne!(port, 0);
        assert_eq!(server.address.ip(), std::net::Ipv4Addr::LOCALHOST);
        let response = request(port, "GET", "/health").await;
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert_eq!(
            response.split_once("\r\n\r\n").unwrap().1,
            r#"{"status":"ok"}"#
        );
        server.stop().await;
        assert!(TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).is_err());
    }

    #[tokio::test]
    async fn health_rejects_non_loopback_host_and_has_no_data_or_mutation_routes() {
        let server = Server::start().await.unwrap();
        let port = server.address.port();
        let host = format!("127.0.0.1:{port}");
        for (method, path, headers) in [
            ("GET", "/health", vec![("Host", "example.invalid")]),
            ("GET", "/shops", vec![("Host", "example.invalid")]),
            ("POST", "/health", vec![("Host", "example.invalid")]),
            ("GET", "/health", vec![]),
            (
                "GET",
                "/health",
                vec![("Host", host.as_str()), ("Host", host.as_str())],
            ),
        ] {
            let response = request_with_headers(port, method, path, &headers).await;
            assert!(
                response.starts_with("HTTP/1.1 400 Bad Request"),
                "{method} {path} with {headers:?} returned {response:?}"
            );
        }
        for path in [
            "/shops",
            "/recovery-key",
            "/database_recovery_key",
            "/database_recovery_key_redisplay",
        ] {
            for method in ["GET", "POST"] {
                assert!(
                    request(port, method, path)
                        .await
                        .starts_with("HTTP/1.1 404 Not Found"),
                    "{method} {path}"
                );
            }
        }
        assert!(request(port, "POST", "/health")
            .await
            .starts_with("HTTP/1.1 405 Method Not Allowed"));
        server.stop().await;
    }

    #[tokio::test]
    async fn rejects_browser_origin_and_cross_site_fetch_metadata() {
        let server = Server::start().await.unwrap();
        let port = server.address.port();
        let host = format!("127.0.0.1:{port}");
        let self_origin = format!("http://127.0.0.1:{port}");
        for headers in [
            vec![
                ("Host", host.as_str()),
                ("Origin", "https://example.invalid"),
            ],
            vec![("Host", host.as_str()), ("Origin", self_origin.as_str())],
            vec![("Host", host.as_str()), ("Sec-Fetch-Site", "cross-site")],
            vec![("Host", host.as_str()), ("Sec-Fetch-Site", "same-site")],
            vec![
                ("Host", host.as_str()),
                ("Sec-Fetch-Site", "none"),
                ("Sec-Fetch-Site", "cross-site"),
            ],
        ] {
            let response = request_with_headers(port, "GET", "/health", &headers).await;
            assert!(
                response.starts_with("HTTP/1.1 403 Forbidden"),
                "headers {headers:?} returned {response:?}"
            );
        }
        let native_like = request_with_headers(
            port,
            "GET",
            "/health",
            &[("Host", host.as_str()), ("Sec-Fetch-Site", "none")],
        )
        .await;
        assert!(native_like.starts_with("HTTP/1.1 200 OK"));
        let same_origin = request_with_headers(
            port,
            "GET",
            "/health",
            &[("Host", host.as_str()), ("Sec-Fetch-Site", "same-origin")],
        )
        .await;
        assert!(same_origin.starts_with("HTTP/1.1 200 OK"));
        server.stop().await;
    }

    #[tokio::test]
    async fn shutdown_is_bounded_even_with_an_accepted_keep_alive_partial_request() {
        let server = Server::start().await.unwrap();
        let port = server.address.port();
        let mut connection = tokio::task::spawn_blocking(move || {
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            write!(
                stream,
                "GET /health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: keep-alive\r\n\r\n"
            )
            .unwrap();
            let mut buf = [0u8; 512];
            let mut read = 0;
            while read < buf.len() {
                let n = stream.read(&mut buf[read..]).unwrap();
                assert!(n > 0, "keep-alive health response closed early");
                read += n;
                if buf[..read].windows(15).any(|w| w == br#"{"status":"ok"}"#) {
                    break;
                }
            }
            let first = std::str::from_utf8(&buf[..read]).unwrap();
            assert!(first.starts_with("HTTP/1.1 200 OK"));
            stream.write_all(b"GET /health HTTP/1.1\r\n").unwrap();
            stream
        })
        .await
        .unwrap();
        tokio::time::timeout(Duration::from_secs(3), server.stop())
            .await
            .expect("shutdown exceeded its deadline");
        let _ = connection.write_all(b"\r\n");
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    }

    #[tokio::test]
    async fn status_is_unavailable_after_server_task_exits() {
        let server = Server::start().await.unwrap();
        server.task.abort();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
        while !server.task.is_finished() && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(server.status(), ServerStatus::Unavailable);
    }

    #[tokio::test]
    async fn occupied_loopback_port_reports_bind_failure() {
        let occupied = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let result = Server::bind(occupied.local_addr().unwrap().port()).await;
        assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::AddrInUse));
    }

    async fn request(port: u16, method: &'static str, path: &'static str) -> String {
        let host = format!("127.0.0.1:{port}");
        request_with_headers(port, method, path, &[("Host", host.as_str())]).await
    }

    async fn request_with_headers(
        port: u16,
        method: &'static str,
        path: &'static str,
        headers: &[(&str, &str)],
    ) -> String {
        let mut raw = format!("{method} {path} HTTP/1.1\r\n");
        for (name, value) in headers {
            raw.push_str(&format!("{name}: {value}\r\n"));
        }
        raw.push_str("Connection: close\r\n\r\n");
        tokio::task::spawn_blocking(move || {
            let mut stream = TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .unwrap();
            stream.write_all(raw.as_bytes()).unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            response
        })
        .await
        .unwrap()
    }
}
