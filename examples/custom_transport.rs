//! A deterministic example using a synthetic response; no network request is made.
use ip_insight_rs::provider::{Provider, RemoteProvider, RemoteService};
use ip_insight_rs::transport::{HttpResponse, Transport, TransportError};
use std::net::IpAddr;

struct ExampleTransport;

impl Transport for ExampleTransport {
    fn get(&self, url: &str) -> Result<HttpResponse, TransportError> {
        assert_eq!(url, "https://api.ip2location.io/?ip=203.0.113.1");
        Ok(HttpResponse {
            status: 200,
            body: br#"{"ip":"203.0.113.1","country_code":"US"}"#.to_vec(),
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let transport = ExampleTransport;
    let source = RemoteProvider::new(&transport, RemoteService::Ip2Location);
    let address: IpAddr = "203.0.113.1".parse()?;
    let result = source.lookup(address)?;
    assert_eq!(
        result
            .location
            .country
            .and_then(|country| country.code)
            .as_deref(),
        Some("US")
    );
    println!("Synthetic lookup succeeded");
    Ok(())
}
