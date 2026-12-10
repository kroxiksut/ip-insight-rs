//! Makes a real DaData request only when run explicitly with a caller-provided key.
#[cfg(all(feature = "http", feature = "dadata"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ip_insight_rs::credentials::ProviderCredentials;
    use ip_insight_rs::dadata::{lookup, UreqTransport};
    use std::net::IpAddr;

    let credentials = ProviderCredentials::from_env()?;
    let key = credentials
        .dadata_key
        .as_deref()
        .ok_or("IP_INSIGHT_DADATA_KEY is not set")?;
    let address: IpAddr = "77.88.8.8".parse()?;
    let result = lookup(&UreqTransport::default(), address, key)?;
    println!("{result:#?}");
    Ok(())
}

#[cfg(not(all(feature = "http", feature = "dadata")))]
fn main() {
    eprintln!("Enable the http and dadata features to run this example");
}
