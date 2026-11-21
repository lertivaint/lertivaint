//! CPF-6R-2 — web compat kırılma raporu (GitHub issue şablonu + docs).

use serde::{Deserialize, Serialize};

pub const CPF6R2_BREAKAGE_REPORT_CONTRACT: &str = "cpf6r2-breakage-v1";
pub const CPF6R2_BREAKAGE_ISSUE_TEMPLATE: &str = "web-compat-regression.yml";
pub const CPF6R2_BREAKAGE_REPORT_URL: &str =
    "https://github.com/lertivaint/lertivaint/issues/new?template=web-compat-regression.yml";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R2BreakageReportFixture {
    pub contract: String,
    pub github_issue_template: bool,
    pub breakage_doc: bool,
    pub settings_report_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R2BreakageReportStatus {
    pub contract: String,
    pub github_issue_template_ready: bool,
    pub breakage_doc_ready: bool,
    pub settings_report_surface_ready: bool,
    pub breakage_report_url: String,
}

fn github_issue_template_ready() -> bool {
    const TEMPLATE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/ISSUE_TEMPLATE/web-compat-regression.yml"
    ));
    TEMPLATE.contains("regression_url")
        && TEMPLATE.contains("fixture_id")
        && TEMPLATE.contains("shell_fix_wave")
}

fn breakage_doc_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/WEB_COMPAT_BREAKAGE_REPORT.md"
    ));
    DOC.contains(CPF6R2_BREAKAGE_REPORT_CONTRACT) && DOC.contains(CPF6R2_BREAKAGE_ISSUE_TEMPLATE)
}

pub fn cpf6r2_breakage_report_fixture() -> Option<Cpf6R2BreakageReportFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6r2-breakage-report-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6r2_breakage_report_status() -> Cpf6R2BreakageReportStatus {
    let fixture = cpf6r2_breakage_report_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6R2_BREAKAGE_REPORT_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf6R2BreakageReportFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6R2BreakageReportStatus {
        contract,
        github_issue_template_ready: ready(|f| f.github_issue_template)
            && github_issue_template_ready(),
        breakage_doc_ready: ready(|f| f.breakage_doc) && breakage_doc_ready(),
        settings_report_surface_ready: ready(|f| f.settings_report_surface),
        breakage_report_url: CPF6R2_BREAKAGE_REPORT_URL.to_string(),
    }
}

pub fn cpf6r2_competitor_contract_ready() -> bool {
    let st = cpf6r2_breakage_report_status();
    cpf6r2_breakage_report_fixture().is_some_and(|f| f.contract == CPF6R2_BREAKAGE_REPORT_CONTRACT)
        && st.github_issue_template_ready
        && st.breakage_doc_ready
        && st.settings_report_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6r2_fixture_parses() {
        let f = cpf6r2_breakage_report_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6R2_BREAKAGE_REPORT_CONTRACT);
    }

    #[test]
    fn cpf6r2_competitor_contract_gate() {
        assert!(cpf6r2_competitor_contract_ready());
    }
}
