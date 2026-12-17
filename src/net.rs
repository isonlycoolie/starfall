//! How we reach the internet: with the system's own certificates, and never waiting forever to connect.
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::Agent;

pub fn agent() -> Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    let connect = Some(Duration::from_secs(10));
    Agent::config_builder().tls_config(tls).timeout_connect(connect).http_status_as_error(false).build().into()
}

#[cfg(test)]
mod tests {
    /// Reaches out for real.
    #[test]
    #[ignore]
    fn services_are_trusted() {
        for s in &crate::brain::SERVICES {
            if s.address.starts_with("https") {
                let r =
                    super::agent().get(format!("{}/models", s.address)).header("Authorization", "Bearer none").call();
                println!("{} {:?}", s.name, r.map(|r| r.status().as_u16()).expect(s.name))
            }
        }
    }
}
