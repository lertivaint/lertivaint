//! Wire Zip, Arc, Page handlers into one hub.

use lertiva_bridge::IntegrationHub;
use lertiva_integration_arc::ArcIntegration;
use lertiva_integration_page::PageIntegration;
use lertiva_integration_zip::ZipIntegration;

pub fn default_hub() -> IntegrationHub {
    let mut hub = IntegrationHub::new();
    hub.register(Box::new(ZipIntegration));
    hub.register(Box::new(ArcIntegration));
    hub.register(Box::new(PageIntegration));
    hub
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_products_dispatch() {
        let hub = default_hub();
        let zip = hub
            .dispatch_str("lertiva://zip/preview/x.zip")
            .expect("zip");
        assert!(zip.title.contains("x.zip"));
        let arc = hub.dispatch_str("lertiva://arc/bookmarks").expect("arc");
        assert_eq!(
            arc.capability,
            lertiva_bridge::BridgeCapability::ArcBookmarks
        );
        let page = hub
            .dispatch_str("lertiva://page/edit?doc=42")
            .expect("page");
        assert!(page.preview_json.contains("42"));
        assert!(!page.preview_json.contains("\"stub_fallback\":true"));

        let arc = hub.dispatch_str("lertiva://arc/graph").expect("arc");
        assert!(arc.preview_json.contains("example.com"));
        assert!(arc.preview_json.contains("lertiva-arc"));
        assert!(arc.preview_json.contains("releases.7z"));
    }
}
