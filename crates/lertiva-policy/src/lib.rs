//! Security policy primitives (CSP, mixed content).

/// Page or subresource transport security (HTTP vs HTTPS).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportSecurity {
    Secure,
    Insecure,
}

/// Subresource categories relevant to mixed content blocking.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SubresourceKind {
    Script,
    Stylesheet,
    Image,
    Xhr,
    Plugin,
}

/// Mixed content handling decision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MixedContentDecision {
    Allow,
    Block,
    /// Active mixed content on HTTPS pages may be upgraded when possible (future).
    Upgrade,
}

/// Evaluates mixed content per strict profile (simplified spec subset).
pub fn mixed_content_decision(
    page: TransportSecurity,
    subresource: TransportSecurity,
    kind: SubresourceKind,
) -> MixedContentDecision {
    if page == TransportSecurity::Secure && subresource == TransportSecurity::Insecure {
        return match kind {
            SubresourceKind::Image => MixedContentDecision::Allow,
            SubresourceKind::Stylesheet => MixedContentDecision::Block,
            SubresourceKind::Script | SubresourceKind::Xhr | SubresourceKind::Plugin => {
                MixedContentDecision::Block
            }
        };
    }
    MixedContentDecision::Allow
}

/// CSP source expression (stub — full grammar in Faz 3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CspSource {
    SelfOrigin,
    Https,
    Host(String),
    None,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CspDirective {
    DefaultSrc(Vec<CspSource>),
    ScriptSrc(Vec<CspSource>),
    ConnectSrc(Vec<CspSource>),
}

/// Content Security Policy container (stub).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ContentSecurityPolicy {
    pub directives: Vec<CspDirective>,
}

impl ContentSecurityPolicy {
    /// Strict default suitable for new documents.
    pub fn strict_default() -> Self {
        Self {
            directives: vec![
                CspDirective::DefaultSrc(vec![CspSource::SelfOrigin]),
                CspDirective::ScriptSrc(vec![CspSource::SelfOrigin]),
                CspDirective::ConnectSrc(vec![CspSource::SelfOrigin, CspSource::Https]),
            ],
        }
    }

    /// Returns whether inline script would be blocked (always true for strict default).
    pub fn blocks_inline_script(&self) -> bool {
        self.directives.iter().any(|d| {
            matches!(
                d,
                CspDirective::ScriptSrc(sources)
                    if sources.iter().all(|src| !matches!(src, CspSource::None))
            )
        })
    }
}

/// Default strictness for shipped builds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SecurityProfile {
    Strict,
    Development,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SitePolicy {
    pub profile: SecurityProfile,
    pub site_isolation: bool,
    pub csp: ContentSecurityPolicy,
}

impl Default for SitePolicy {
    fn default() -> Self {
        Self {
            profile: SecurityProfile::Strict,
            site_isolation: true,
            csp: ContentSecurityPolicy::strict_default(),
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
        assert!(p.csp.blocks_inline_script());
    }

    #[test]
    fn blocks_active_mixed_content_on_https() {
        let d = mixed_content_decision(
            TransportSecurity::Secure,
            TransportSecurity::Insecure,
            SubresourceKind::Script,
        );
        assert_eq!(d, MixedContentDecision::Block);
    }

    #[test]
    fn allows_passive_image_mixed_content() {
        let d = mixed_content_decision(
            TransportSecurity::Secure,
            TransportSecurity::Insecure,
            SubresourceKind::Image,
        );
        assert_eq!(d, MixedContentDecision::Allow);
    }
}
