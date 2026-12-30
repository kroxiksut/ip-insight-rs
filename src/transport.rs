//! Shared transport, response limits, and lookup errors.

/// Maximum number of response bytes accepted after decompression.
pub const MAX_RESPONSE_BYTES: usize = 64 * 1024;

/// A bounded HTTP response supplied by the transport.
///
/// The debug representation omits the body, which may contain sensitive data.
#[derive(Clone)]
pub struct HttpResponse {
    /// HTTP status code.
    pub status: u16,
    /// Response body; transports must enforce the response-size limit while reading.
    pub body: Vec<u8>,
}

impl std::fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpResponse")
            .field("status", &self.status)
            .field("body_len", &self.body.len())
            .finish()
    }
}

/// Failure reported by a caller-provided transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportError {
    /// The request exceeded a time limit.
    TimedOut,
    /// The transport cannot perform authenticated requests.
    AuthenticationUnsupported,
    /// The transport does not support the explicitly requested free IP-API mode.
    FreeModeUnsupported,
    /// The provider rate limit is active, or another ip-api.com Free request holds the gate.
    RateLimited,
    /// The request could not be completed for another reason.
    RequestFailed,
    /// The transport stopped reading because the body exceeded its limit.
    ResponseTooLarge,
}

/// Executes a GET. Implementations must enforce a timeout and the body-size limit.
pub trait Transport {
    /// Fetch the requested URL without silently redirecting or retrying it.
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError>;

    /// Explicit unencrypted ip-api.com Free request. Implementations must honor X-Rl and X-Ttl and coordinate concurrent requests for that rate limit.
    fn get_ip_api_free(&self, _url: &str) -> Result<HttpResponse, TransportError> {
        Err(TransportError::FreeModeUnsupported)
    }
    /// Send a `Token`-scheme authorization header; the default refuses authentication.
    fn get_with_token(&self, _url: &str, _token: &str) -> Result<HttpResponse, TransportError> {
        Err(TransportError::AuthenticationUnsupported)
    }
    /// Send a bearer token in an Authorization header; the default refuses authentication.
    fn get_with_bearer(&self, _url: &str, _token: &str) -> Result<HttpResponse, TransportError> {
        Err(TransportError::AuthenticationUnsupported)
    }

    /// Put a token in the `token` query parameter; the default refuses authentication.
    /// Query tokens can appear in server, proxy and transport trace logs; use only trusted transports and disable URL/wire tracing.
    fn get_with_query_token(
        &self,
        _url: &str,
        _token: &str,
    ) -> Result<HttpResponse, TransportError> {
        Err(TransportError::AuthenticationUnsupported)
    }
    /// Put a key in the `apiKey` query parameter; the default refuses authentication.
    /// Query credentials may be logged by providers, proxies and network traces.
    fn get_with_api_key(&self, _url: &str, _key: &str) -> Result<HttpResponse, TransportError> {
        Err(TransportError::AuthenticationUnsupported)
    }

    /// Put a key in the `key` query parameter; the default refuses authentication.
    /// Query credentials may appear in server, proxy and transport trace logs.
    fn get_with_query_key(&self, _url: &str, _key: &str) -> Result<HttpResponse, TransportError> {
        Err(TransportError::AuthenticationUnsupported)
    }
}

/// Errors that do not disclose the raw response or provider credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The supplied credential is empty or invalid for the selected provider.
    InvalidCredential,
    /// Transport failed or timed out.
    Transport(TransportError),
    /// The response body exceeded the configured limit.
    ResponseTooLarge,
    /// The provider has no matching record for this IP.
    NotFound,
    /// A non-success HTTP status without a structured provider error.
    HttpStatus(u16),
    /// The provider returned an error; its numeric code is optional.
    Provider { status: u16, code: Option<i64> },
    /// A successful response was not a valid JSON object.
    MalformedResponse,
    /// The response omitted an IP or supplied an invalid IP.
    InvalidIp,
    /// The provider returned a different IP than was requested.
    IpMismatch,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IP lookup failed: {self:?}")
    }
}
impl std::error::Error for Error {}

/// Synchronous HTTPS transport with a 10-second network-operation timeout and no redirects.
///
/// The ip-api.com Free mode uses HTTP and holds a process-local rate-limit gate
/// until response headers arrive. A concurrent call returns
/// [TransportError::RateLimited] rather than waiting for the gate.
/// This interface does not provide cancellation of an in-progress request.
#[cfg(feature = "http")]
pub struct UreqTransport {
    agent: ureq::Agent,
}

#[cfg(feature = "http")]
impl Default for UreqTransport {
    fn default() -> Self {
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        Self {
            agent: config.into(),
        }
    }
}

#[cfg(feature = "http")]
impl UreqTransport {
    fn build_request(
        &self,
        url: &str,
        token: Option<&str>,
    ) -> Result<ureq::RequestBuilder<ureq::typestate::WithoutBody>, TransportError> {
        let mut request = self.agent.get(url);
        if let Some(token) = token {
            if !valid_bearer(token) {
                return Err(TransportError::RequestFailed);
            }
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        Ok(request)
    }

    fn build_token_request(
        &self,
        url: &str,
        token: &str,
    ) -> Result<ureq::RequestBuilder<ureq::typestate::WithoutBody>, TransportError> {
        if !valid_bearer(token) {
            return Err(TransportError::RequestFailed);
        }
        Ok(self
            .agent
            .get(url)
            .header("Authorization", format!("Token {token}"))
            .header("Accept", "application/json"))
    }

    fn execute(&self, url: &str, token: Option<&str>) -> Result<HttpResponse, TransportError> {
        self.execute_request(self.build_request(url, token)?)
    }

    fn execute_request(
        &self,
        request: ureq::RequestBuilder<ureq::typestate::WithoutBody>,
    ) -> Result<HttpResponse, TransportError> {
        let response = request.call().map_err(|error| match error {
            ureq::Error::Timeout(_) => TransportError::TimedOut,
            ureq::Error::Io(ref io) if io.kind() == std::io::ErrorKind::TimedOut => {
                TransportError::TimedOut
            }
            _ => TransportError::RequestFailed,
        })?;
        Self::read_response(response)
    }

    fn read_response(
        mut response: ureq::http::Response<ureq::Body>,
    ) -> Result<HttpResponse, TransportError> {
        use std::io::Read;
        let status = response.status().as_u16();
        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((MAX_RESPONSE_BYTES + 1) as u64)
            .read_to_end(&mut body)
            .map_err(|error| {
                // ureq's body reader can wrap its timeout in an io::Error of kind Other.
                let nested_timeout = match error
                    .get_ref()
                    .and_then(|inner| inner.downcast_ref::<ureq::Error>())
                {
                    Some(ureq::Error::Timeout(_)) => true,
                    Some(ureq::Error::Io(inner)) => inner.kind() == std::io::ErrorKind::TimedOut,
                    _ => false,
                };
                if error.kind() == std::io::ErrorKind::TimedOut || nested_timeout {
                    TransportError::TimedOut
                } else {
                    TransportError::RequestFailed
                }
            })?;
        if body.len() > MAX_RESPONSE_BYTES {
            return Err(TransportError::ResponseTooLarge);
        }
        Ok(HttpResponse { status, body })
    }
}

#[cfg(feature = "http")]
impl Transport for UreqTransport {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        self.execute(url, None)
    }
    #[cfg(feature = "ip-api-com")]
    fn get_ip_api_free(&self, url: &str) -> Result<HttpResponse, TransportError> {
        if !url.starts_with("http://ip-api.com/json/") {
            return Err(TransportError::RequestFailed);
        }
        static GATE: std::sync::OnceLock<std::sync::Mutex<FreeRateGate>> =
            std::sync::OnceLock::new();
        static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
        let mut gate =
            lock_free_gate(GATE.get_or_init(|| std::sync::Mutex::new(FreeRateGate::default())))?;
        let now = std::time::Instant::now();
        if !gate.permits(now) {
            return Err(TransportError::RateLimited);
        }
        let agent = AGENT.get_or_init(|| {
            ureq::Agent::config_builder()
                .https_only(false)
                .timeout_global(Some(std::time::Duration::from_secs(10)))
                .max_redirects(0)
                .http_status_as_error(false)
                .build()
                .into()
        });
        let response = match agent.get(url).call() {
            Ok(response) => response,
            Err(error) => {
                gate.observe(None, None, false, std::time::Instant::now());
                return Err(match error {
                    ureq::Error::Timeout(_) => TransportError::TimedOut,
                    ureq::Error::Io(ref io) if io.kind() == std::io::ErrorKind::TimedOut => {
                        TransportError::TimedOut
                    }
                    _ => TransportError::RequestFailed,
                });
            }
        };
        let remaining = response
            .headers()
            .get("X-Rl")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u32>().ok());
        let ttl = response
            .headers()
            .get("X-Ttl")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());
        gate.observe(
            remaining,
            ttl,
            response.status().as_u16() == 429,
            std::time::Instant::now(),
        );
        drop(gate);
        Self::read_response(response)
    }
    fn get_with_token(&self, url: &str, token: &str) -> Result<HttpResponse, TransportError> {
        self.execute_request(self.build_token_request(url, token)?)
    }
    fn get_with_bearer(&self, url: &str, token: &str) -> Result<HttpResponse, TransportError> {
        self.execute(url, Some(token))
    }
    fn get_with_query_token(&self, url: &str, token: &str) -> Result<HttpResponse, TransportError> {
        if !valid_query_token(token) {
            return Err(TransportError::RequestFailed);
        }
        self.execute_request(self.agent.get(url).query("token", token))
    }
    fn get_with_api_key(&self, url: &str, key: &str) -> Result<HttpResponse, TransportError> {
        if !valid_query_token(key) {
            return Err(TransportError::RequestFailed);
        }
        self.execute_request(self.agent.get(url).query("apiKey", key))
    }
    fn get_with_query_key(&self, url: &str, key: &str) -> Result<HttpResponse, TransportError> {
        if !valid_query_token(key) {
            return Err(TransportError::RequestFailed);
        }
        self.execute_request(self.agent.get(url).query("key", key))
    }
}

#[cfg(all(feature = "http", feature = "ip-api-com"))]
fn lock_free_gate(
    gate: &std::sync::Mutex<FreeRateGate>,
) -> Result<std::sync::MutexGuard<'_, FreeRateGate>, TransportError> {
    match gate.try_lock() {
        Ok(guard) => Ok(guard),
        Err(std::sync::TryLockError::WouldBlock) => Err(TransportError::RateLimited),
        Err(std::sync::TryLockError::Poisoned(_)) => Err(TransportError::RequestFailed),
    }
}

#[cfg(all(feature = "http", feature = "ip-api-com"))]
#[derive(Default)]
struct FreeRateGate {
    until: Option<std::time::Instant>,
    blocked: bool,
}
#[cfg(all(feature = "http", feature = "ip-api-com"))]
impl FreeRateGate {
    fn permits(&self, now: std::time::Instant) -> bool {
        !self.blocked && self.until.is_none_or(|until| now >= until)
    }
    fn observe(
        &mut self,
        remaining: Option<u32>,
        ttl: Option<u64>,
        throttled: bool,
        now: std::time::Instant,
    ) {
        if throttled || remaining.is_none() || remaining == Some(0) {
            self.until = now.checked_add(std::time::Duration::from_secs(
                ttl.filter(|n| *n > 0).unwrap_or(60),
            ));
            self.blocked = self.until.is_none();
        } else {
            self.until = None;
            self.blocked = false;
        }
    }
}
#[cfg(any(
    feature = "http",
    feature = "twoip-io",
    feature = "ipapi-co",
    feature = "ip-api-com",
    feature = "ipgeolocation-io"
))]
pub(crate) fn valid_query_token(token: &str) -> bool {
    !token.is_empty() && token.len() <= 1024 && !token.chars().any(char::is_control)
}

pub(crate) fn valid_bearer(token: &str) -> bool {
    if token.is_empty() || token.len() > 1024 {
        return false;
    }
    let body = token.trim_end_matches('=');
    !body.is_empty()
        && body.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'+' | b'/')
        })
}
#[cfg(all(test, feature = "http"))]
mod tests {
    use super::*;

    #[test]
    fn token_scheme_uses_header_and_never_places_key_in_url() {
        let transport = UreqTransport::default();
        let request = transport.build_token_request("https://suggestions.dadata.ru/suggestions/api/4_1/rs/iplocate/address?ip=203.0.113.42", "synthetic-token").unwrap();
        assert_eq!(
            request.headers_ref().unwrap()["authorization"],
            "Token synthetic-token"
        );
        assert_eq!(request.headers_ref().unwrap()["accept"], "application/json");
        assert!(!request
            .uri_ref()
            .unwrap()
            .to_string()
            .contains("synthetic-token"));
        assert!(transport
            .build_token_request("https://suggestions.dadata.ru/", "bad\nkey")
            .is_err());
    }

    #[test]
    fn bearer_is_sent_as_header_and_never_placed_in_url() {
        let transport = UreqTransport::default();
        let request = transport
            .build_request(
                "https://api.ipinfo.io/lite/192.0.2.1",
                Some("synthetic-token"),
            )
            .unwrap();
        assert_eq!(
            request.headers_ref().unwrap()["authorization"],
            "Bearer synthetic-token"
        );
        assert!(!request
            .uri_ref()
            .unwrap()
            .to_string()
            .contains("synthetic-token"));
    }
}

#[cfg(all(test, feature = "http"))]
mod query_tests {
    use super::*;
    use ureq::http::{Request, Response};
    use ureq::middleware::MiddlewareNext;
    use ureq::{Body, SendBody};

    fn inspect(
        request: Request<SendBody<'_>>,
        _: MiddlewareNext<'_>,
    ) -> Result<Response<Body>, ureq::Error> {
        assert_eq!(
            request.uri().query(),
            Some("token=fake%2Btoken%26admin%3D1")
        );
        assert!(request.headers().get("authorization").is_none());
        Err(ureq::Error::ConnectionFailed)
    }

    fn inspect_api_key(
        request: Request<SendBody<'_>>,
        _: MiddlewareNext<'_>,
    ) -> Result<Response<Body>, ureq::Error> {
        assert_eq!(
            request.uri().query(),
            Some("ip=203.0.113.42&apiKey=fake%2Bkey%26admin%3D1")
        );
        Err(ureq::Error::ConnectionFailed)
    }
    #[test]
    fn api_key_cannot_inject_another_query_parameter() {
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .middleware(inspect_api_key)
            .build();
        let transport = UreqTransport {
            agent: config.into(),
        };
        assert!(matches!(
            transport.get_with_api_key(
                "https://api.ipgeolocation.io/v3/ipgeo?ip=203.0.113.42",
                "fake+key&admin=1"
            ),
            Err(TransportError::RequestFailed)
        ));
    }
    fn inspect_key(
        request: Request<SendBody<'_>>,
        _: MiddlewareNext<'_>,
    ) -> Result<Response<Body>, ureq::Error> {
        assert_eq!(request.uri().query(), Some("key=fake%2Bkey%26admin%3D1"));
        assert!(request.headers().get("authorization").is_none());
        Err(ureq::Error::ConnectionFailed)
    }
    #[test]
    fn query_key_is_encoded_as_one_parameter() {
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .middleware(inspect_key)
            .build();
        let transport = UreqTransport {
            agent: config.into(),
        };
        let result =
            transport.get_with_query_key("https://ipapi.co/192.0.2.1/json/", "fake+key&admin=1");
        assert!(matches!(result, Err(TransportError::RequestFailed)));
    }
    #[test]
    fn query_credentials_are_encoded_as_one_parameter() {
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .middleware(inspect)
            .build();
        let transport = UreqTransport {
            agent: config.into(),
        };
        let result =
            transport.get_with_query_token("https://api.2ip.io/192.0.2.1", "fake+token&admin=1");
        assert!(matches!(result, Err(TransportError::RequestFailed)));
    }
}

#[cfg(all(test, feature = "http", feature = "ip-api-com"))]
mod free_limit_tests {
    use super::*;
    use std::time::{Duration, Instant};
    #[test]
    fn concurrent_free_lookup_does_not_wait_for_busy_gate() {
        use std::sync::{mpsc, Arc, Mutex};
        use std::thread;

        let gate = Arc::new(Mutex::new(FreeRateGate::default()));
        let held = gate.lock().unwrap();
        let other_gate = Arc::clone(&gate);
        let (sender, receiver) = mpsc::channel();
        let worker = thread::spawn(move || {
            let result = lock_free_gate(&other_gate).map(|_| ());
            sender.send(result).unwrap();
        });
        let result = receiver.recv_timeout(Duration::from_millis(500));
        drop(held);
        worker.join().unwrap();
        assert_eq!(result, Ok(Err(TransportError::RateLimited)));
        assert!(lock_free_gate(&gate).is_ok());
    }

    #[test]
    fn exhausted_or_missing_headers_prevent_requests_until_reset() {
        let now = Instant::now();
        let mut gate = FreeRateGate::default();
        gate.observe(Some(0), Some(17), false, now);
        assert!(!gate.permits(now + Duration::from_secs(16)));
        assert!(gate.permits(now + Duration::from_secs(17)));
        gate.observe(None, None, false, now);
        assert!(!gate.permits(now + Duration::from_secs(59)));
        assert!(gate.permits(now + Duration::from_secs(60)));
        gate.observe(Some(4), Some(22), true, now);
        assert!(!gate.permits(now + Duration::from_secs(21)));
        assert!(gate.permits(now + Duration::from_secs(22)));
    }
}

#[cfg(all(test, feature = "http"))]
mod body_limit_regression_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    fn serve_once(
        body: Vec<u8>,
        declared_length: usize,
        gzip: bool,
    ) -> Result<HttpResponse, TransportError> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let worker = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("test server accept failed: {error}"),
                }
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = [0u8; 2048];
            let _ = socket.read(&mut request).unwrap();
            let encoding = if gzip {
                "Content-Encoding: gzip\r\n"
            } else {
                ""
            };
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Length: {declared_length}\r\n{encoding}Connection: close\r\n\r\n").unwrap();
            socket.write_all(&body).unwrap();
        });
        let config = ureq::Agent::config_builder()
            .https_only(false)
            .proxy(None)
            .timeout_global(Some(Duration::from_secs(5)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        let transport = UreqTransport {
            agent: config.into(),
        };
        let response = transport.get(&format!("http://{address}/"));
        worker.join().unwrap();
        response
    }

    #[test]
    fn response_limit_applies_after_gzip_decompression() {
        // A 98-byte gzip stream expands to 65,537 bytes.
        let compressed = vec![
            31, 139, 8, 0, 0, 0, 0, 0, 2, 10, 237, 193, 129, 0, 0, 0, 0, 195, 32, 205, 249, 147,
            252, 32, 85, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 192, 13, 115, 47, 157, 103, 1, 0, 1, 0,
        ];
        let length = compressed.len();
        assert!(matches!(
            serve_once(compressed, length, true),
            Err(TransportError::ResponseTooLarge)
        ));

        let exact = vec![b'X'; MAX_RESPONSE_BYTES];
        assert_eq!(
            serve_once(exact, MAX_RESPONSE_BYTES, false)
                .unwrap()
                .body
                .len(),
            MAX_RESPONSE_BYTES
        );
    }

    #[test]
    fn truncated_body_is_a_transport_failure_not_a_partial_success() {
        assert!(matches!(
            serve_once(b"partial".to_vec(), 1024, false),
            Err(TransportError::RequestFailed)
        ));
    }
}

#[cfg(all(test, feature = "http"))]
mod timeout_regression_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    fn stalled_response(send_headers: bool) -> Result<HttpResponse, TransportError> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let worker = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("test server accept failed: {error}"),
                }
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = [0u8; 2048];
            let _ = socket.read(&mut request).unwrap();
            if send_headers {
                socket
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n")
                    .unwrap();
                socket.flush().unwrap();
            }
            std::thread::sleep(Duration::from_millis(900));
        });
        let config = ureq::Agent::config_builder()
            .https_only(false)
            .proxy(None)
            .timeout_global(Some(Duration::from_millis(250)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        let transport = UreqTransport {
            agent: config.into(),
        };
        let url = format!("http://{address}/");
        let response = if send_headers {
            // Prove the headers arrived before exercising the shared body reader.
            let response = transport
                .agent
                .get(&url)
                .call()
                .expect("headers should arrive");
            UreqTransport::read_response(response)
        } else {
            transport.get(&url)
        };
        worker.join().unwrap();
        response
    }

    #[test]
    fn stalled_headers_report_timeout() {
        assert!(matches!(
            stalled_response(false),
            Err(TransportError::TimedOut)
        ));
    }

    #[test]
    fn stalled_body_reports_timeout() {
        assert!(matches!(
            stalled_response(true),
            Err(TransportError::TimedOut)
        ));
    }
}
