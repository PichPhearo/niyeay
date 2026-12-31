//! How Niyeay talks to other computers. Only after a click of the user.

use std::time::Duration;

use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

const CONNECT_TIME: Duration = Duration::from_secs(20);
/// A connection that sends nothing for this long is given up.
const SILENCE: Duration = Duration::from_secs(30);

/// Only tests use connections that are not safe.
pub fn agent(https_only: bool) -> Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        // The certificates of Windows, so it also works in company networks.
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    Agent::config_builder()
        .tls_config(tls)
        .https_only(https_only)
        .http_status_as_error(false)
        .timeout_resolve(Some(CONNECT_TIME))
        .timeout_connect(Some(CONNECT_TIME))
        .timeout_recv_response(Some(SILENCE))
        .timeout_per_read(Some(SILENCE))
        .build()
        .into()
}
