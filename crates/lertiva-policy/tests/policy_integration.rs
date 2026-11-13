use lertiva_policy::{
    mixed_content_decision, ContentSecurityPolicy, CspDirective, CspSource, MixedContentDecision,
    PermissionsPolicy, ReferrerPolicy, SecurityProfile, SitePolicy, SubresourceKind,
    TransportSecurity,
};

#[test]
fn blocks_stylesheet_and_xhr_mixed_content_on_https() {
    for kind in [
        SubresourceKind::Stylesheet,
        SubresourceKind::Xhr,
        SubresourceKind::Plugin,
    ] {
        let d =
            mixed_content_decision(TransportSecurity::Secure, TransportSecurity::Insecure, kind);
        assert_eq!(d, MixedContentDecision::Block);
    }
}

#[test]
fn allows_http_page_subresources() {
    for kind in [
        SubresourceKind::Script,
        SubresourceKind::Image,
        SubresourceKind::Stylesheet,
    ] {
        let d = mixed_content_decision(
            TransportSecurity::Insecure,
            TransportSecurity::Insecure,
            kind,
        );
        assert_eq!(d, MixedContentDecision::Allow);
    }
}

#[test]
fn csp_inline_script_gate_matrix() {
    let strict = ContentSecurityPolicy::strict_default();
    assert!(strict.blocks_inline_script());
    let none_src = ContentSecurityPolicy {
        directives: vec![CspDirective::ScriptSrc(vec![CspSource::None])],
    };
    assert!(!none_src.blocks_inline_script());
    let mixed = ContentSecurityPolicy {
        directives: vec![CspDirective::ScriptSrc(vec![
            CspSource::SelfOrigin,
            CspSource::None,
        ])],
    };
    assert!(!mixed.blocks_inline_script());
    let host_only = ContentSecurityPolicy {
        directives: vec![CspDirective::ScriptSrc(vec![CspSource::Host(
            "cdn.example".into(),
        )])],
    };
    assert!(host_only.blocks_inline_script());
}

#[test]
fn development_profile_fields() {
    let p = SitePolicy {
        profile: SecurityProfile::Development,
        site_isolation: false,
        csp: ContentSecurityPolicy::default(),
        referrer_policy: ReferrerPolicy::StrictOriginWhenCrossOrigin,
        permissions: PermissionsPolicy::default(),
    };
    assert_eq!(p.profile, SecurityProfile::Development);
    assert!(!p.site_isolation);
    assert_eq!(
        mixed_content_decision(
            TransportSecurity::Secure,
            TransportSecurity::Secure,
            SubresourceKind::Script,
        ),
        MixedContentDecision::Allow,
    );
}
