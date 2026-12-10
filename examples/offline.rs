//! Opens an application-supplied DB-IP City Lite database; no network request is made.
#[cfg(feature = "dbip-city")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ip_insight_rs::offline::DbIpCity;
    use ip_insight_rs::provider::Provider;
    use std::net::IpAddr;
    use std::path::PathBuf;

    let path = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("provide a DB-IP City Lite MMDB path")?,
    );
    let database = DbIpCity::open(path)?;
    let address: IpAddr = "8.8.8.8".parse()?;
    println!("{:#?}", database.lookup(address)?);
    Ok(())
}

#[cfg(not(feature = "dbip-city"))]
fn main() {
    eprintln!("Enable the dbip-city feature to run this example");
}
