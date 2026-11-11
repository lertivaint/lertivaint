//! Security policy primitives (CSP, mixed content) — expand in Faz 3.

/// Default strictness for shipped builds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityProfile {
    /// Blocks active mixed content, strict third-party cookies default.
    Strict,
    /// Relaxed for local dev only.
    Development,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SitePolicy {
    pub profile: SecurityProfile,
    pub site_isolation: bool,
}

impl Default for SitePolicy {
    fn default() -> Self {
        Self {
            profile: SecurityProfile::Strict,
            site_isolation: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_strict_and_isolated() {
        let p = SitePolicy::default();
        assert_eq!(p.profile, SecurityProfile::Strict);
        assert!(p.site_isolation);
    }
}
