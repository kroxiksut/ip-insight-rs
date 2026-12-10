#![no_main]
use ip_insight_rs::online::ip_api_com::{
    lookup, HttpResponse, Transport, TransportError, MAX_RESPONSE_BYTES,
};
use libfuzzer_sys::fuzz_target;
use std::net::{IpAddr, Ipv4Addr};
struct Response<'a>(&'a [u8]);
impl Transport for Response<'_> {
    fn get(&self, _: &str) -> Result<HttpResponse, TransportError> {
        Err(TransportError::AuthenticationUnsupported)
    }
    fn get_with_query_key(&self, _: &str, _: &str) -> Result<HttpResponse, TransportError> {
        Ok(HttpResponse {
            status: 200,
            body: self.0.to_vec(),
        })
    }
}
fuzz_target!(|data: &[u8]| {
    let bounded = &data[..data.len().min(MAX_RESPONSE_BYTES)];
    let ip = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
    let _ = lookup(&Response(bounded), ip, "synthetic-key");
});
