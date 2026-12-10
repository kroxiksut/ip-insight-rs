//! Makes a real IP2Location.io request only when run explicitly.
#[cfg(feature = "http")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ip_insight_rs::ip2location::{lookup, UreqTransport};
    use std::net::IpAddr;

    let address: IpAddr = "8.8.8.8".parse()?;
    let result = lookup(&UreqTransport::default(), address)?;
    println!("{result:#?}");
    Ok(())
}

#[cfg(not(feature = "http"))]
fn main() {
    eprintln!("Enable the http feature to run this example");
}
