//! Scheduled Grafana contact apply workflow metadata (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaContactScheduleStatus {
    pub workflow_file: &'static str,
    pub schedule_cron: &'static str,
    pub verify_script: &'static str,
    pub apply_script: &'static str,
}

pub fn grafana_contact_schedule_status() -> GrafanaContactScheduleStatus {
    GrafanaContactScheduleStatus {
        workflow_file: ".github/workflows/grafana-contact-schedule.yml",
        schedule_cron: "0 6 * * 1",
        verify_script: "scripts/verify-grafana-contact-schedule.mjs",
        apply_script: "scripts/apply-grafana-contact.mjs",
    }
}
