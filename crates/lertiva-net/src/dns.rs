use std::net::IpAddr;

use crate::NetError;

/// DNS resolver contract (real resolver in network process, Faz 2+).
pub trait DnsResolver: Send + Sync {
    fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, NetError>;
}

#[derive(Clone, Debug, Default)]
pub struct MockDnsResolver {
    records: std::collections::HashMap<String, Vec<IpAddr>>,
}

impl MockDnsResolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, host: &str, addrs: Vec<IpAddr>) {
        self.records.insert(host.to_string(), addrs);
    }
}

impl DnsResolver for MockDnsResolver {
    fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, NetError> {
        self.records
            .get(host)
            .cloned()
            .ok_or(NetError::DnsNotFound { host: host.into() })
    }
}
