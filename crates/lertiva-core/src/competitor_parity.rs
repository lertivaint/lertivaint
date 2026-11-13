//! Kod Faz C1–C13 — rakip olgunluk kaydı (Chrome/Firefox referans %100 = verify-c*).

/// Referans olgun tarayıcı yüzdesi (ölçek C hedefi).
pub const CHROME_FIREFOX_REFERENCE_PERCENT: u8 = 100;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompetitorDimension {
    pub id: &'static str,
    pub label: &'static str,
    pub verify_script: &'static str,
}

/// Matris: B/C boyutları — her satır bir `verify-c*` kapısına bağlı.
pub const DIMENSIONS: &[CompetitorDimension] = &[
    CompetitorDimension {
        id: "C1",
        label: "rust_core",
        verify_script: "verify-c1-core-competitor.mjs",
    },
    CompetitorDimension {
        id: "C2",
        label: "shell",
        verify_script: "verify-c2-shell-competitor.mjs",
    },
    CompetitorDimension {
        id: "C3",
        label: "cef_engine",
        verify_script: "verify-c3-cef-competitor.mjs",
    },
    CompetitorDimension {
        id: "C4",
        label: "sandbox",
        verify_script: "verify-c4-sandbox-competitor.mjs",
    },
    CompetitorDimension {
        id: "C5",
        label: "osr_gpu",
        verify_script: "verify-c5-osr-competitor.mjs",
    },
    CompetitorDimension {
        id: "C6",
        label: "lertiva",
        verify_script: "verify-c6-lertiva-competitor.mjs",
    },
    CompetitorDimension {
        id: "C7",
        label: "distribution",
        verify_script: "verify-c7-distribution-competitor.mjs",
    },
    CompetitorDimension {
        id: "C8",
        label: "sdl",
        verify_script: "verify-c8-sdl-competitor.mjs",
    },
    CompetitorDimension {
        id: "C9",
        label: "web_compat",
        verify_script: "verify-c9-web-compat-competitor.mjs",
    },
    CompetitorDimension {
        id: "C10",
        label: "extensions",
        verify_script: "verify-c10-extensions-competitor.mjs",
    },
    CompetitorDimension {
        id: "C11",
        label: "devtools",
        verify_script: "verify-c11-devtools-competitor.mjs",
    },
    CompetitorDimension {
        id: "C12",
        label: "mobile",
        verify_script: "verify-c12-mobile-competitor.mjs",
    },
    CompetitorDimension {
        id: "C13",
        label: "sync_pwa",
        verify_script: "verify-c13-sync-competitor.mjs",
    },
];

pub fn competitor_matrix_dimensions() -> usize {
    DIMENSIONS.len()
}

/// C1 — matris mühürlü (13 boyut).
pub fn c1_core_competitor_gate() -> bool {
    competitor_matrix_dimensions() == 13
        && CHROME_FIREFOX_REFERENCE_PERCENT == 100
        && !DIMENSIONS.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c1_core_competitor_gate_sealed() {
        assert!(c1_core_competitor_gate());
    }

    #[test]
    fn competitor_scripts_unique_ids() {
        let mut ids = DIMENSIONS.iter().map(|d| d.id).collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), DIMENSIONS.len());
    }
}
