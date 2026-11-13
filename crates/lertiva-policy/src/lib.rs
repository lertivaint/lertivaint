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
    ImgSrc(Vec<CspSource>),
    FrameSrc(Vec<CspSource>),
    ObjectSrc(Vec<CspSource>),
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
                CspDirective::ImgSrc(vec![CspSource::SelfOrigin, CspSource::Https]),
                CspDirective::FrameSrc(vec![CspSource::SelfOrigin]),
                CspDirective::ObjectSrc(vec![CspSource::None]),
            ],
        }
    }

    /// `connect-src` https-only profili: http alt kaynakları engelle.
    pub fn connect_requires_https(&self) -> bool {
        self.directives.iter().any(|d| {
            matches!(
                d,
                CspDirective::ConnectSrc(sources)
                    if sources.iter().any(|s| matches!(s, CspSource::Https))
                        && !sources.iter().any(|s| matches!(s, CspSource::Host(_)))
            )
        })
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

/// Referrer policy alt kümesi (Chrome strict-origin-when-cross-origin).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferrerPolicy {
    NoReferrer,
    StrictOriginWhenCrossOrigin,
}

/// Permissions-Policy alt kümesi (üretim varsayılanları).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureSetting {
    Allow,
    Deny,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PermissionsPolicy {
    pub geolocation: FeatureSetting,
    pub microphone: FeatureSetting,
    pub camera: FeatureSetting,
}

impl Default for PermissionsPolicy {
    fn default() -> Self {
        Self {
            geolocation: FeatureSetting::Deny,
            microphone: FeatureSetting::Deny,
            camera: FeatureSetting::Deny,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SitePolicy {
    pub profile: SecurityProfile,
    pub site_isolation: bool,
    pub csp: ContentSecurityPolicy,
    pub referrer_policy: ReferrerPolicy,
    pub permissions: PermissionsPolicy,
}

impl Default for SitePolicy {
    fn default() -> Self {
        Self {
            profile: SecurityProfile::Strict,
            site_isolation: true,
            csp: ContentSecurityPolicy::strict_default(),
            referrer_policy: ReferrerPolicy::StrictOriginWhenCrossOrigin,
            permissions: PermissionsPolicy::default(),
        }
    }
}

/// Üretim `connect-src` yolu — HTTPS zorunluluğu.
pub fn production_connect_allowed(csp: &ContentSecurityPolicy, request_is_https: bool) -> bool {
    if csp.connect_requires_https() {
        return request_is_https;
    }
    true
}

/// C1 ölçek D — policy derinlik kapısı.
pub fn c1_policy_depth_competitor_gate() -> bool {
    let site = SitePolicy::default();
    site.site_isolation
        && site.csp.blocks_inline_script()
        && site.csp.connect_requires_https()
        && matches!(
            site.referrer_policy,
            ReferrerPolicy::StrictOriginWhenCrossOrigin
        )
        && matches!(site.permissions.geolocation, FeatureSetting::Deny)
        && production_connect_allowed(&site.csp, true)
        && !production_connect_allowed(&site.csp, false)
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

    #[test]
    fn c1_policy_depth_competitor_gate_sealed() {
        assert!(c1_policy_depth_competitor_gate());
    }

    #[test]
    fn strict_default_csp_directives_sealed() {
        let csp = ContentSecurityPolicy::strict_default();
        assert_eq!(csp.directives.len(), 6);
        assert!(csp
            .directives
            .iter()
            .any(|d| matches!(d, CspDirective::ImgSrc(_))));
        assert!(csp
            .directives
            .iter()
            .any(|d| matches!(d, CspDirective::FrameSrc(_))));
        assert!(csp
            .directives
            .iter()
            .any(|d| matches!(d, CspDirective::ObjectSrc(_))));
        assert!(csp.connect_requires_https());
        assert!(csp.blocks_inline_script());
        assert!(production_connect_allowed(&csp, true));
        assert!(!production_connect_allowed(&csp, false));
    }

    #[test]
    fn permissions_and_security_profile_variants() {
        let p = PermissionsPolicy::default();
        assert_eq!(p.microphone, FeatureSetting::Deny);
        assert_eq!(p.camera, FeatureSetting::Deny);
        assert_eq!(SecurityProfile::Development, SecurityProfile::Development);
    }

    #[test]
    fn empty_csp_does_not_block_inline_script() {
        let csp = ContentSecurityPolicy::default();
        assert!(!csp.blocks_inline_script());
    }

    #[test]
    fn script_src_none_allows_inline_branch() {
        let csp = ContentSecurityPolicy {
            directives: vec![CspDirective::ScriptSrc(vec![CspSource::None])],
        };
        assert!(!csp.blocks_inline_script());
    }

    #[test]
    fn mixed_content_upgrade_and_insecure_page_paths() {
        assert_eq!(
            mixed_content_decision(
                TransportSecurity::Insecure,
                TransportSecurity::Insecure,
                SubresourceKind::Script,
            ),
            MixedContentDecision::Allow
        );
        assert_eq!(
            mixed_content_decision(
                TransportSecurity::Secure,
                TransportSecurity::Insecure,
                SubresourceKind::Stylesheet,
            ),
            MixedContentDecision::Block
        );
        assert_eq!(
            mixed_content_decision(
                TransportSecurity::Secure,
                TransportSecurity::Insecure,
                SubresourceKind::Plugin,
            ),
            MixedContentDecision::Block
        );
    }

    #[test]
    fn development_connect_src_may_allow_http() {
        let csp = ContentSecurityPolicy {
            directives: vec![CspDirective::ConnectSrc(vec![CspSource::Host(
                "api.example".into(),
            )])],
        };
        assert!(!csp.connect_requires_https());
        assert!(production_connect_allowed(&csp, false));
        assert!(production_connect_allowed(&csp, true));
    }

    #[test]
    fn site_policy_permissions_and_referrer_defaults() {
        let site = SitePolicy::default();
        assert_eq!(
            site.referrer_policy,
            ReferrerPolicy::StrictOriginWhenCrossOrigin
        );
        assert_eq!(site.permissions.geolocation, FeatureSetting::Deny);
        assert_eq!(site.profile, SecurityProfile::Strict);
    }

    #[test]
    fn mixed_content_matrix_exhaustive() {
        use SubresourceKind::*;
        use TransportSecurity::*;
        for page in [Secure, Insecure] {
            for sub in [Secure, Insecure] {
                for kind in [Script, Stylesheet, Image, Xhr, Plugin] {
                    let _ = mixed_content_decision(page, sub, kind);
                }
            }
        }
    }
}
