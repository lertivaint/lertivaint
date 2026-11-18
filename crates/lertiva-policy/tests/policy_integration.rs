use lertiva_policy::{
    mixed_content_decision, ContentSecurityPolicy, CspDirective, CspSource, MixedContentDecision,
    SecurityProfile, SitePolicy, SubresourceKind, TransportSecurity,
};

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
fn allows_secure_page_subresources() {
    for kind in [
        SubresourceKind::Script,
        SubresourceKind::Image,
        SubresourceKind::Stylesheet,
        SubresourceKind::Xhr,
        SubresourceKind::Plugin,
    ] {
        let d = mixed_content_decision(TransportSecurity::Secure, TransportSecurity::Secure, kind);
        assert_eq!(d, MixedContentDecision::Allow);
    }
}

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
    assert!(ContentSecurityPolicy::default().directives.is_empty());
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
    let connect_only = ContentSecurityPolicy {
        directives: vec![CspDirective::ConnectSrc(vec![CspSource::Https])],
    };
    assert!(!connect_only.blocks_inline_script());
    let default_src_only = ContentSecurityPolicy {
        directives: vec![CspDirective::DefaultSrc(vec![CspSource::SelfOrigin])],
    };
    assert!(!default_src_only.blocks_inline_script());
}

#[test]
fn development_profile_fields() {
    let p = SitePolicy {
        profile: SecurityProfile::Development,
        site_isolation: false,
        csp: ContentSecurityPolicy::default(),
    };
    assert_eq!(p.profile, SecurityProfile::Development);
    assert!(!p.site_isolation);
}

#[test]
fn csp_source_and_directive_clone_eq() {
    let host = CspSource::Host("a.example".into());
    assert_eq!(host.clone(), host);
    let dir = CspDirective::ConnectSrc(vec![CspSource::Https]);
    assert_eq!(dir, dir.clone());
}

#[test]
fn production_path_strict_site_policy_and_mixed_content() {
    let p = SitePolicy::default();
    assert!(p.site_isolation);
    assert_eq!(
        mixed_content_decision(
            TransportSecurity::Secure,
            TransportSecurity::Secure,
            SubresourceKind::Script,
        ),
        MixedContentDecision::Allow,
    );
}
