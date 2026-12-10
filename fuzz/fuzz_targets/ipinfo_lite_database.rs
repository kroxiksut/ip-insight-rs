#![no_main]
use ip_insight_rs::{offline::IpinfoLite, provider::Provider};
use libfuzzer_sys::fuzz_target;
use std::net::{IpAddr, Ipv4Addr};
fuzz_target!(|data: &[u8]| {
    let bounded = &data[..data.len().min(64 * 1024)];
    if let Ok(provider) = IpinfoLite::from_bytes(bounded.to_vec()) {
        let _ = provider.lookup(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)));
    }
});
