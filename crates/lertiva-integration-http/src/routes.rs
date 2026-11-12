use crate::guard;
use lertiva_bridge::{parse_lertiva_url, LertivaIntegration, LertivaRequest};
use lertiva_integration_arc::ArcIntegration;
use lertiva_integration_page::PageIntegration;
use lertiva_integration_zip::ZipIntegration;

pub fn handle(url: &str, method: &str) -> (u16, String) {
    if method != "GET" {
        return (405, r#"{"error":"method not allowed"}"#.into());
    }
    if !guard::url_allowed(url) {
        return (414, r#"{"error":"uri too long"}"#.into());
    }
    let path = url.split('?').next().unwrap_or(url);
    match path {
        "/health" => (200, r#"{"ok":true}"#.into()),
        "/v1/metrics/osr-e2e" => osr_e2e_metrics_route(),
        "/v1/metrics/prometheus" => osr_e2e_prometheus_route(),
        "/v1/status/renderer-profile" => renderer_profile_status_route(),
        "/v1/status/grafana-cloud" => grafana_cloud_status_route(),
        "/v1/status/deploy-profile" => deploy_profile_status_route(),
        "/v1/status/grafana-alerts" => grafana_alert_channels_route(),
        "/v1/status/grafana-contact-provision" => grafana_contact_provision_route(),
        "/v1/status/grafana-contact-schedule" => grafana_contact_schedule_route(),
        "/v1/status/branch-protection-link" => branch_protection_link_route(),
        "/v1/status/vulkan-dlsym" => vulkan_dlsym_status_route(),
        "/v1/status/vulkan-dispatch" => vulkan_dispatch_status_route(),
        "/v1/status/grafana-org-secrets" => grafana_org_secrets_route(),
        "/v1/status/github-branch-protection" => github_branch_protection_route(),
        "/v1/status/grafana-org-apply-gate" => grafana_org_apply_gate_route(),
        "/v1/status/github-pat-scope" => github_pat_scope_route(),
        "/v1/status/grafana-apply-audit" => grafana_apply_audit_route(),
        "/v1/status/vulkan-present-sync" => vulkan_present_sync_route(),
        "/v1/status/vulkan-acquire-next-image" => vulkan_acquire_next_image_route(),
        "/v1/status/grafana-audit-ship" => grafana_audit_ship_route(),
        "/v1/status/branch-protection-drift" => branch_protection_drift_route(),
        "/v1/status/vulkan-wsi-surface" => vulkan_wsi_surface_route(),
        "/v1/status/grafana-audit-sigv4-put" => grafana_audit_sigv4_put_route(),
        "/v1/status/branch-drift-grafana-alert" => branch_drift_grafana_alert_route(),
        "/v1/status/vulkan-swapchain-extent" => vulkan_swapchain_extent_route(),
        "/v1/status/grafana-audit-presign-get" => grafana_audit_presign_get_route(),
        "/v1/status/branch-drift-slack-webhook" => branch_drift_slack_webhook_route(),
        "/v1/status/vulkan-swapchain-image-count" => vulkan_swapchain_image_count_route(),
        "/v1/status/grafana-audit-lifecycle-tag" => grafana_audit_lifecycle_tag_route(),
        "/v1/status/branch-drift-pagerduty" => branch_drift_pagerduty_route(),
        "/v1/status/vulkan-swapchain-recreate" => vulkan_swapchain_recreate_route(),
        "/v1/status/grafana-audit-object-version" => grafana_audit_object_version_route(),
        "/v1/status/branch-drift-opsgenie" => branch_drift_opsgenie_route(),
        "/v1/status/vulkan-present-region" => vulkan_present_region_route(),
        "/v1/status/grafana-audit-glacier" => grafana_audit_glacier_route(),
        "/v1/status/branch-drift-statuspage" => branch_drift_statuspage_route(),
        "/v1/status/vulkan-present-timing" => vulkan_present_timing_route(),
        "/v1/status/grafana-audit-legal-hold" => grafana_audit_legal_hold_route(),
        "/v1/status/branch-drift-incidentio" => branch_drift_incidentio_route(),
        "/v1/status/vulkan-present-mode-fifo" => vulkan_present_mode_fifo_route(),
        "/v1/status/grafana-audit-mfa-delete-lock" => grafana_audit_mfa_delete_lock_route(),
        "/v1/status/branch-drift-zenduty" => branch_drift_zenduty_route(),
        "/v1/status/vulkan-present-wait-idle" => vulkan_present_wait_idle_route(),
        "/v1/status/grafana-audit-replication-lock" => grafana_audit_replication_lock_route(),
        "/v1/status/branch-drift-splunk-hec" => branch_drift_splunk_hec_route(),
        "/v1/status/vulkan-present-fence-recycle" => vulkan_present_fence_recycle_route(),
        "/v1/status/grafana-audit-inventory-manifest" => grafana_audit_inventory_manifest_route(),
        "/v1/status/branch-drift-datadog-events" => branch_drift_datadog_events_route(),
        "/v1/status/vulkan-present-semaphore-pool" => vulkan_present_semaphore_pool_route(),
        "/v1/status/grafana-audit-restore-point" => grafana_audit_restore_point_route(),
        "/v1/status/branch-drift-newrelic-events" => branch_drift_newrelic_events_route(),
        "/v1/status/vulkan-present-shared-image" => vulkan_present_shared_image_route(),
        "/v1/status/grafana-audit-worm-lock" => grafana_audit_worm_lock_route(),
        "/v1/status/branch-drift-azure-monitor" => branch_drift_azure_monitor_route(),
        "/v1/status/vulkan-present-compositor-layer" => vulkan_present_compositor_layer_route(),
        "/v1/status/grafana-audit-bucket-policy-lock" => grafana_audit_bucket_policy_lock_route(),
        "/v1/status/branch-drift-dynatrace-events" => branch_drift_dynatrace_events_route(),
        "/v1/status/vulkan-present-hdr-metadata" => vulkan_present_hdr_metadata_route(),
        "/v1/status/grafana-audit-encryption-default" => grafana_audit_encryption_default_route(),
        "/v1/status/branch-drift-sumo-logic" => branch_drift_sumo_logic_route(),
        "/v1/status/vulkan-present-color-space" => vulkan_present_color_space_route(),
        "/v1/status/grafana-audit-inventory-verify" => grafana_audit_inventory_verify_route(),
        "/v1/status/branch-drift-victorops" => branch_drift_victorops_route(),
        "/v1/status/vulkan-present-gamma-ramp" => vulkan_present_gamma_ramp_route(),
        "/v1/status/grafana-audit-access-log-ship" => grafana_audit_access_log_ship_route(),
        "/v1/status/branch-drift-xmatters" => branch_drift_xmatters_route(),
        "/v1/status/vulkan-present-eotf-curve" => vulkan_present_eotf_curve_route(),
        "/v1/status/grafana-audit-multipart-upload" => grafana_audit_multipart_upload_route(),
        "/v1/status/branch-drift-servicenow" => branch_drift_servicenow_route(),
        "/v1/status/vulkan-present-tonemap-lut" => vulkan_present_tonemap_lut_route(),
        "/v1/status/grafana-audit-checksum-manifest" => grafana_audit_checksum_manifest_route(),
        "/v1/status/branch-drift-jira" => branch_drift_jira_route(),
        "/v1/status/vulkan-present-wide-gamut-matrix" => vulkan_present_wide_gamut_matrix_route(),
        "/v1/status/grafana-audit-event-notify" => grafana_audit_event_notify_route(),
        "/v1/status/branch-drift-linear" => branch_drift_linear_route(),
        "/v1/status/vulkan-present-chromatic-adaptation" => {
            vulkan_present_chromatic_adaptation_route()
        }
        "/v1/status/grafana-audit-glacier-restore-notify" => {
            grafana_audit_glacier_restore_notify_route()
        }
        "/v1/status/branch-drift-gitlab" => branch_drift_gitlab_route(),
        "/v1/status/vulkan-present-white-point-trim" => vulkan_present_white_point_trim_route(),
        "/v1/status/grafana-audit-replicate-notify" => grafana_audit_replicate_notify_route(),
        "/v1/status/branch-drift-azure-devops" => branch_drift_azure_devops_route(),
        "/v1/status/vulkan-present-contrast-reserve" => vulkan_present_contrast_reserve_route(),
        "/v1/status/grafana-audit-inventory-delivery-notify" => {
            grafana_audit_inventory_delivery_notify_route()
        }
        "/v1/status/branch-drift-opsgenie-escalation" => branch_drift_opsgenie_escalation_route(),
        "/v1/status/vulkan-present-perceptual-quantizer" => {
            vulkan_present_perceptual_quantizer_route()
        }
        "/v1/status/grafana-audit-legal-hold-release-notify" => {
            grafana_audit_legal_hold_release_notify_route()
        }
        "/v1/status/branch-drift-newrelic-issue" => branch_drift_newrelic_issue_route(),
        "/v1/status/vulkan-present-hlg-ootf" => vulkan_present_hlg_ootf_route(),
        "/v1/status/grafana-audit-mfa-delete-complete-notify" => {
            grafana_audit_mfa_delete_complete_notify_route()
        }
        "/v1/status/branch-drift-pagerduty-schedule" => branch_drift_pagerduty_schedule_route(),
        "/v1/status/vulkan-present-sdr-fallback-curve" => vulkan_present_sdr_fallback_curve_route(),
        "/v1/status/grafana-audit-worm-lock-complete-notify" => {
            grafana_audit_worm_lock_complete_notify_route()
        }
        "/v1/status/branch-drift-statuspage-component" => branch_drift_statuspage_component_route(),
        "/v1/status/vulkan-present-display-mapping-lut" => {
            vulkan_present_display_mapping_lut_route()
        }
        "/v1/status/grafana-audit-checksum-manifest-notify" => {
            grafana_audit_checksum_manifest_notify_route()
        }
        "/v1/status/branch-drift-victorops-timeline" => branch_drift_victorops_timeline_route(),
        "/v1/status/vulkan-present-metadata-embed-tag" => vulkan_present_metadata_embed_tag_route(),
        "/v1/status/grafana-audit-presign-expiry-notify" => {
            grafana_audit_presign_expiry_notify_route()
        }
        "/v1/status/branch-drift-xmatters-note" => branch_drift_xmatters_note_route(),
        "/v1/status/vulkan-present-frame-stamp-hash" => vulkan_present_frame_stamp_hash_route(),
        "/v1/status/grafana-audit-ship-completion-notify" => {
            grafana_audit_ship_completion_notify_route()
        }
        "/v1/status/branch-drift-servicenow-catalog" => branch_drift_servicenow_catalog_route(),
        "/v1/status/vulkan-present-overlay-blend" => vulkan_present_overlay_blend_route(),
        "/v1/status/grafana-audit-replication-lag-notify" => {
            grafana_audit_replication_lag_notify_route()
        }
        "/v1/status/branch-drift-splunk-saved-search" => branch_drift_splunk_saved_search_route(),
        "/v1/status/vulkan-present-damage-region-clip" => vulkan_present_damage_region_clip_route(),
        "/v1/status/grafana-audit-inventory-stale-notify" => {
            grafana_audit_inventory_stale_notify_route()
        }
        "/v1/status/branch-drift-datadog-monitor-mute" => branch_drift_datadog_monitor_mute_route(),
        "/v1/status/vulkan-present-hdr-static-metadata-block" => {
            vulkan_present_hdr_static_metadata_block_route()
        }
        "/v1/status/grafana-audit-legal-hold-pending-notify" => {
            grafana_audit_legal_hold_pending_notify_route()
        }
        "/v1/status/grafana-audit-legal-hold-pending-stale-notify" => {
            grafana_audit_legal_hold_pending_stale_notify_route()
        }
        "/v1/status/branch-drift-newrelic-deployment-marker" => {
            branch_drift_newrelic_deployment_marker_route()
        }
        "/v1/status/vulkan-present-wait-idle-barrier" => vulkan_present_wait_idle_barrier_route(),
        "/v1/status/grafana-audit-restore-point-expiry-notify" => {
            grafana_audit_restore_point_expiry_notify_route()
        }
        "/v1/status/grafana-audit-restore-point-expiry-stale-notify" => {
            grafana_audit_restore_point_expiry_stale_notify_route()
        }
        "/v1/status/branch-drift-incidentio-timeline-note" => {
            branch_drift_incidentio_timeline_note_route()
        }
        "/v1/status/vulkan-present-fence-recycle-batch" => {
            vulkan_present_fence_recycle_batch_route()
        }
        "/v1/status/grafana-audit-glacier-archive-notify" => {
            grafana_audit_glacier_archive_notify_route()
        }
        "/v1/status/branch-drift-zenduty-oncall-override" => {
            branch_drift_zenduty_oncall_override_route()
        }
        "/v1/status/vulkan-present-semaphore-pool-warmup" => {
            vulkan_present_semaphore_pool_warmup_route()
        }
        "/v1/status/grafana-audit-worm-lock-pending-notify" => {
            grafana_audit_worm_lock_pending_notify_route()
        }
        "/v1/status/branch-drift-linear-label-sync" => branch_drift_linear_label_sync_route(),
        "/v1/status/vulkan-present-shared-image-handoff" => {
            vulkan_present_shared_image_handoff_route()
        }
        "/v1/status/grafana-audit-mfa-delete-pending-notify" => {
            grafana_audit_mfa_delete_pending_notify_route()
        }
        "/v1/status/branch-drift-jira-component-sync" => branch_drift_jira_component_sync_route(),
        "/v1/status/vulkan-present-compositor-layer-submit" => {
            vulkan_present_compositor_layer_submit_route()
        }
        "/v1/status/grafana-audit-checksum-manifest-stale-notify" => {
            grafana_audit_checksum_manifest_stale_notify_route()
        }
        "/v1/status/branch-drift-gitlab-mr-label-sync" => branch_drift_gitlab_mr_label_sync_route(),
        "/v1/status/vulkan-present-frame-latch-signal" => vulkan_present_frame_latch_signal_route(),
        "/v1/status/grafana-audit-presign-expiry-stale-notify" => {
            grafana_audit_presign_expiry_stale_notify_route()
        }
        "/v1/status/grafana-audit-presign-get-stale-notify" => {
            grafana_audit_presign_get_stale_notify_route()
        }
        "/v1/status/branch-drift-azure-devops-work-item-label-sync" => {
            branch_drift_azure_devops_work_item_label_sync_route()
        }
        "/v1/status/vulkan-present-display-refresh-tick" => {
            vulkan_present_display_refresh_tick_route()
        }
        "/v1/status/grafana-audit-ship-completion-stale-notify" => {
            grafana_audit_ship_completion_stale_notify_route()
        }
        "/v1/status/branch-drift-dynatrace-event-tag-sync" => {
            branch_drift_dynatrace_event_tag_sync_route()
        }
        "/v1/status/vulkan-present-vsync-arm" => vulkan_present_vsync_arm_route(),
        "/v1/status/grafana-audit-replication-lag-stale-notify" => {
            grafana_audit_replication_lag_stale_notify_route()
        }
        "/v1/status/grafana-audit-glacier-archive-stale-notify" => {
            grafana_audit_glacier_archive_stale_notify_route()
        }
        "/v1/status/grafana-audit-glacier-restore-stale-notify" => {
            grafana_audit_glacier_restore_stale_notify_route()
        }
        "/v1/status/branch-drift-splunk-saved-search-tag-sync" => {
            branch_drift_splunk_saved_search_tag_sync_route()
        }
        "/v1/status/vulkan-present-swapchain-retire-handshake" => {
            vulkan_present_swapchain_retire_handshake_route()
        }
        "/v1/status/grafana-audit-inventory-delivery-stale-notify" => {
            grafana_audit_inventory_delivery_stale_notify_route()
        }
        "/v1/status/branch-drift-datadog-monitor-tag-sync" => {
            branch_drift_datadog_monitor_tag_sync_route()
        }
        "/v1/status/vulkan-present-queue-drain-fence" => vulkan_present_queue_drain_fence_route(),
        "/v1/status/grafana-audit-access-log-gap-stale-notify" => {
            grafana_audit_access_log_gap_stale_notify_route()
        }
        "/v1/status/branch-drift-sumo-logic-event-tag-sync" => {
            branch_drift_sumo_logic_event_tag_sync_route()
        }
        "/v1/status/vulkan-present-queue-flush-barrier" => {
            vulkan_present_queue_flush_barrier_route()
        }
        "/v1/status/grafana-audit-access-log-ship-stale-notify" => {
            grafana_audit_access_log_ship_stale_notify_route()
        }
        "/v1/status/branch-drift-victorops-timeline-tag-sync" => {
            branch_drift_victorops_timeline_tag_sync_route()
        }
        "/v1/status/vulkan-present-queue-idle-signal" => vulkan_present_queue_idle_signal_route(),
        "/v1/status/grafana-audit-event-notify-stale-notify" => {
            grafana_audit_event_notify_stale_notify_route()
        }
        "/v1/status/branch-drift-xmatters-note-tag-sync" => {
            branch_drift_xmatters_note_tag_sync_route()
        }
        "/v1/status/vulkan-present-queue-completion-fence" => {
            vulkan_present_queue_completion_fence_route()
        }
        "/v1/status/grafana-audit-replicate-notify-stale-notify" => {
            grafana_audit_replicate_notify_stale_notify_route()
        }
        "/v1/status/branch-drift-servicenow-catalog-tag-sync" => {
            branch_drift_servicenow_catalog_tag_sync_route()
        }
        "/v1/status/vulkan-present-queue-teardown-signal" => {
            vulkan_present_queue_teardown_signal_route()
        }
        "/v1/status/vulkan-present-queue-reset-barrier" => {
            vulkan_present_queue_reset_barrier_route()
        }
        "/v1/status/vulkan-present-queue-reinit-handshake" => {
            vulkan_present_queue_reinit_handshake_route()
        }
        "/v1/status/vulkan-present-queue-warm-resume-signal" => {
            vulkan_present_queue_warm_resume_signal_route()
        }
        "/v1/status/vulkan-present-queue-device-relink-fence" => {
            vulkan_present_queue_device_relink_fence_route()
        }
        "/v1/status/vulkan-present-queue-submit-relink-handshake" => {
            vulkan_present_queue_submit_relink_handshake_route()
        }
        "/v1/status/vulkan-present-queue-present-resubmit-gate" => {
            vulkan_present_queue_present_resubmit_gate_route()
        }
        "/v1/status/vulkan-present-queue-vsync-rearm-latch" => {
            vulkan_present_queue_vsync_rearm_latch_route()
        }
        "/v1/status/vulkan-present-queue-swapchain-tick-align" => {
            vulkan_present_queue_swapchain_tick_align_route()
        }
        "/v1/status/vulkan-present-queue-frame-pacing-latch" => {
            vulkan_present_queue_frame_pacing_latch_route()
        }
        "/v1/status/vulkan-present-queue-display-phase-lock" => {
            vulkan_present_queue_display_phase_lock_route()
        }
        "/v1/status/vulkan-present-queue-refresh-cadence-gate" => {
            vulkan_present_queue_refresh_cadence_gate_route()
        }
        "/v1/status/vulkan-present-queue-compositor-yield-gate" => {
            vulkan_present_queue_compositor_yield_gate_route()
        }
        "/v1/status/vulkan-present-queue-submit-throttle-gate" => {
            vulkan_present_queue_submit_throttle_gate_route()
        }
        "/v1/status/vulkan-present-queue-retire-defer-gate" => {
            vulkan_present_queue_retire_defer_gate_route()
        }
        "/v1/status/vulkan-present-queue-swapchain-recycle-defer" => {
            vulkan_present_queue_swapchain_recycle_defer_route()
        }
        "/v1/status/vulkan-present-queue-present-idle-stretch" => {
            vulkan_present_queue_present_idle_stretch_route()
        }
        "/v1/status/vulkan-present-queue-flush-stretch" => {
            vulkan_present_queue_flush_stretch_route()
        }
        "/v1/status/vulkan-present-queue-drain-stretch" => {
            vulkan_present_queue_drain_stretch_route()
        }
        "/v1/status/vulkan-present-queue-warmup-stretch" => {
            vulkan_present_queue_warmup_stretch_route()
        }
        "/v1/status/vulkan-present-queue-barrier-stretch" => {
            vulkan_present_queue_barrier_stretch_route()
        }
        "/v1/status/vulkan-present-queue-completion-stretch" => {
            vulkan_present_queue_completion_stretch_route()
        }
        "/v1/status/vulkan-present-queue-signal-stretch" => {
            vulkan_present_queue_signal_stretch_route()
        }
        "/v1/status/vulkan-present-queue-teardown-stretch" => {
            vulkan_present_queue_teardown_stretch_route()
        }
        "/v1/status/vulkan-present-queue-reset-stretch" => {
            vulkan_present_queue_reset_stretch_route()
        }
        "/v1/status/vulkan-present-queue-reinit-stretch" => {
            vulkan_present_queue_reinit_stretch_route()
        }
        "/v1/status/vulkan-present-queue-device-relink-stretch" => {
            vulkan_present_queue_device_relink_stretch_route()
        }
        "/v1/status/vulkan-present-queue-warm-resume-stretch" => {
            vulkan_present_queue_warm_resume_stretch_route()
        }
        "/v1/status/vulkan-present-queue-submit-relink-stretch" => {
            vulkan_present_queue_submit_relink_stretch_route()
        }
        "/v1/status/vulkan-present-queue-present-resubmit-stretch" => {
            vulkan_present_queue_present_resubmit_stretch_route()
        }
        "/v1/status/vulkan-present-queue-compositor-yield-stretch" => {
            vulkan_present_queue_compositor_yield_stretch_route()
        }
        "/v1/status/vulkan-present-queue-refresh-cadence-stretch" => {
            vulkan_present_queue_refresh_cadence_stretch_route()
        }
        "/v1/status/vulkan-present-queue-submit-throttle-stretch" => {
            vulkan_present_queue_submit_throttle_stretch_route()
        }
        "/v1/status/vulkan-present-queue-display-phase-lock-stretch" => {
            vulkan_present_queue_display_phase_lock_stretch_route()
        }
        "/v1/status/vulkan-present-queue-frame-pacing-latch-stretch" => {
            vulkan_present_queue_frame_pacing_latch_stretch_route()
        }
        "/v1/status/vulkan-present-queue-swapchain-tick-align-stretch" => {
            vulkan_present_queue_swapchain_tick_align_stretch_route()
        }
        "/v1/status/vulkan-present-queue-vsync-rearm-latch-stretch" => {
            vulkan_present_queue_vsync_rearm_latch_stretch_route()
        }
        "/v1/status/vulkan-present-queue-present-resubmit-gate-stretch" => {
            vulkan_present_queue_present_resubmit_gate_stretch_route()
        }
        "/v1/status/branch-drift-dynatrace-deployment-marker-tag-sync" => {
            branch_drift_dynatrace_deployment_marker_tag_sync_route()
        }
        "/v1/status/branch-drift-gitlab-mr-label-tag-sync" => {
            branch_drift_gitlab_mr_label_tag_sync_route()
        }
        "/v1/status/branch-drift-jira-component-tag-sync" => {
            branch_drift_jira_component_tag_sync_route()
        }
        "/v1/status/branch-drift-pagerduty-schedule-tag-sync" => {
            branch_drift_pagerduty_schedule_tag_sync_route()
        }
        "/v1/status/grafana-audit-multipart-upload-stale-notify" => {
            grafana_audit_multipart_upload_stale_notify_route()
        }
        "/v1/status/branch-drift-opsgenie-escalation-tag-sync" => {
            branch_drift_opsgenie_escalation_tag_sync_route()
        }
        "/v1/preview" => zip_preview(url),
        "/v1/graph" => arc_preview(url),
        "/v1/doc" => page_preview(query_param(url, "doc")),
        _ => (404, format!(r#"{{"error":"not found","path":"{path}"}}"#)),
    }
}

fn grafana_contact_schedule_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_contact_schedule_status();
    (
        200,
        format!(
            r#"{{"workflow_file":"{}","schedule_cron":"{}","verify_script":"{}","apply_script":"{}"}}"#,
            st.workflow_file, st.schedule_cron, st.verify_script, st.apply_script
        ),
    )
}

fn branch_protection_link_route() -> (u16, String) {
    let st = lertiva_bridge::branch_protection_environment_link();
    (
        200,
        format!(
            r#"{{"doc_path":"{}","link_manifest":"{}","environment_rules_path":"{}","verify_script":"{}"}}"#,
            st.doc_path, st.link_manifest, st.environment_rules_path, st.verify_script
        ),
    )
}

fn vulkan_dlsym_status_route() -> (u16, String) {
    let st = lertiva_bridge::vulkan_dlsym_present_status();
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"{}","symbol":"{}","tauri_command":"{}"}}"#,
            st.enabled, st.env_key, st.symbol, st.tauri_command
        ),
    )
}

fn vulkan_dispatch_status_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR","tauri_command":"stage_osr_gpu_vk_dispatch_present_view","requires_dlsym":true}}"#,
            enabled
        ),
    )
}

fn grafana_org_secrets_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_org_secrets_manifest();
    let names = st
        .secret_names
        .iter()
        .map(|n| format!(r#""{n}""#))
        .collect::<Vec<_>>()
        .join(",");
    (
        200,
        format!(
            r#"{{"doc_path":"{}","manifest_path":"{}","verify_script":"{}","secret_names":[{names}]}}"#,
            st.doc_path, st.manifest_path, st.verify_script
        ),
    )
}

fn github_branch_protection_route() -> (u16, String) {
    let st = lertiva_bridge::github_branch_protection_api_status();
    let apply = lertiva_bridge::github_branch_protect_apply_enabled();
    (
        200,
        format!(
            r#"{{"apply_script":"{}","verify_script":"{}","link_manifest":"{}","apply_enabled":{},"env_apply_key":"{}"}}"#,
            st.apply_script, st.verify_script, st.link_manifest, apply, st.env_apply_key
        ),
    )
}

fn grafana_org_apply_gate_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_org_apply_gate_status();
    let enabled = lertiva_bridge::grafana_org_apply_gate_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"env_gate_key":"{}","doc_path":"{}","manifest_path":"{}","verify_script":"{}"}}"#,
            enabled, st.env_gate_key, st.doc_path, st.manifest_path, st.verify_script
        ),
    )
}

fn github_pat_scope_route() -> (u16, String) {
    let st = lertiva_bridge::github_pat_scope_audit_status();
    let enabled = lertiva_bridge::github_pat_scope_audit_enabled();
    let scopes = st
        .required_scopes
        .iter()
        .map(|s| format!(r#""{s}""#))
        .collect::<Vec<_>>()
        .join(",");
    (
        200,
        format!(
            r#"{{"audit_enabled":{},"audit_script":"{}","verify_script":"{}","doc_path":"{}","required_scopes":[{scopes}],"env_audit_key":"{}"}}"#,
            enabled, st.audit_script, st.verify_script, st.doc_path, st.env_audit_key
        ),
    )
}

fn grafana_apply_audit_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_apply_audit_export_status();
    let enabled = lertiva_bridge::grafana_apply_audit_export_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"export_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","env_export_key":"{}"}}"#,
            enabled,
            st.export_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.env_export_key
        ),
    )
}

fn vulkan_present_sync_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SYNC","tauri_command":"stage_osr_gpu_vk_present_sync_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_acquire_next_image_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE","tauri_command":"stage_osr_gpu_vk_acquire_next_image_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_ship_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_object_store_status();
    let enabled = lertiva_bridge::grafana_audit_object_store_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"ship_script":"{}","verify_script":"{}","doc_path":"{}","object_key":"{}","env_ship_key":"{}"}}"#,
            enabled, st.ship_script, st.verify_script, st.doc_path, st.object_key, st.env_ship_key
        ),
    )
}

fn branch_protection_drift_route() -> (u16, String) {
    let st = lertiva_bridge::branch_protection_drift_status();
    let enabled = lertiva_bridge::branch_protection_drift_detect_enabled();
    (
        200,
        format!(
            r#"{{"detect_enabled":{},"detect_script":"{}","verify_script":"{}","doc_path":"{}","link_manifest":"{}","env_detect_key":"{}"}}"#,
            enabled,
            st.detect_script,
            st.verify_script,
            st.doc_path,
            st.link_manifest,
            st.env_detect_key
        ),
    )
}

fn vulkan_wsi_surface_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_WSI_SURFACE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_WSI_SURFACE","tauri_command":"stage_osr_gpu_vk_wsi_surface_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_sigv4_put_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_sigv4_put_status();
    let enabled = lertiva_bridge::grafana_audit_sigv4_put_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"put_script":"{}","verify_script":"{}","doc_path":"{}","env_put_key":"{}"}}"#,
            enabled, st.put_script, st.verify_script, st.doc_path, st.env_put_key
        ),
    )
}

fn branch_drift_grafana_alert_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_grafana_alert_status();
    let enabled = lertiva_bridge::branch_drift_grafana_alert_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_alert_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_alert_key
        ),
    )
}

fn vulkan_swapchain_extent_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT","tauri_command":"stage_osr_gpu_vk_swapchain_extent_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_presign_get_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_presign_get_status();
    let enabled = lertiva_bridge::grafana_audit_presign_get_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"presign_script":"{}","verify_script":"{}","doc_path":"{}","object_key":"{}","env_presign_key":"{}"}}"#,
            enabled,
            st.presign_script,
            st.verify_script,
            st.doc_path,
            st.object_key,
            st.env_presign_key
        ),
    )
}

fn branch_drift_slack_webhook_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_slack_webhook_status();
    let enabled = lertiva_bridge::branch_drift_slack_webhook_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_webhook_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_webhook_key
        ),
    )
}

fn vulkan_swapchain_image_count_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT","tauri_command":"stage_osr_gpu_vk_swapchain_image_count_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_lifecycle_tag_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_lifecycle_tag_status();
    let enabled = lertiva_bridge::grafana_audit_lifecycle_tag_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"tag_script":"{}","verify_script":"{}","doc_path":"{}","tag_example_path":"{}","object_key":"{}","env_tag_key":"{}"}}"#,
            enabled,
            st.tag_script,
            st.verify_script,
            st.doc_path,
            st.tag_example_path,
            st.object_key,
            st.env_tag_key
        ),
    )
}

fn branch_drift_pagerduty_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_pagerduty_status();
    let enabled = lertiva_bridge::branch_drift_pagerduty_route_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"route_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_route_key":"{}"}}"#,
            enabled,
            st.route_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_route_key
        ),
    )
}

fn vulkan_swapchain_recreate_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE","tauri_command":"stage_osr_gpu_vk_swapchain_recreate_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_object_version_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_object_version_status();
    let enabled = lertiva_bridge::grafana_audit_object_version_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"version_script":"{}","verify_script":"{}","doc_path":"{}","manifest_example_path":"{}","object_key":"{}","env_version_key":"{}"}}"#,
            enabled,
            st.version_script,
            st.verify_script,
            st.doc_path,
            st.manifest_example_path,
            st.object_key,
            st.env_version_key
        ),
    )
}

fn branch_drift_opsgenie_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_opsgenie_status();
    let enabled = lertiva_bridge::branch_drift_opsgenie_bridge_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_region_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_REGION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_REGION","tauri_command":"stage_osr_gpu_vk_present_region_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_glacier_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_glacier_transition_status();
    let enabled = lertiva_bridge::grafana_audit_glacier_transition_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"transition_script":"{}","verify_script":"{}","doc_path":"{}","policy_example_path":"{}","object_key":"{}","env_transition_key":"{}"}}"#,
            enabled,
            st.transition_script,
            st.verify_script,
            st.doc_path,
            st.policy_example_path,
            st.object_key,
            st.env_transition_key
        ),
    )
}

fn branch_drift_statuspage_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_statuspage_status();
    let enabled = lertiva_bridge::branch_drift_statuspage_update_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"update_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_update_key":"{}"}}"#,
            enabled,
            st.update_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_update_key
        ),
    )
}

fn vulkan_present_timing_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_TIMING")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_TIMING","tauri_command":"stage_osr_gpu_vk_present_timing_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_legal_hold_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_legal_hold_status();
    let enabled = lertiva_bridge::grafana_audit_legal_hold_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_hold_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_hold_key
        ),
    )
}

fn branch_drift_incidentio_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_incidentio_status();
    let enabled = lertiva_bridge::branch_drift_incidentio_webhook_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_mode_fifo_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_MODE_FIFO","tauri_command":"stage_osr_gpu_vk_present_mode_fifo_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_mfa_delete_lock_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_mfa_delete_lock_status();
    let enabled = lertiva_bridge::grafana_audit_mfa_delete_lock_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_lock_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_lock_key
        ),
    )
}

fn branch_drift_zenduty_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_zenduty_status();
    let enabled = lertiva_bridge::branch_drift_zenduty_webhook_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_wait_idle_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE","tauri_command":"stage_osr_gpu_vk_present_wait_idle_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_replication_lock_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_replication_lock_status();
    let enabled = lertiva_bridge::grafana_audit_replication_lock_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_lock_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_lock_key
        ),
    )
}

fn branch_drift_splunk_hec_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_splunk_hec_status();
    let enabled = lertiva_bridge::branch_drift_splunk_hec_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_fence_recycle_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE","tauri_command":"stage_osr_gpu_vk_present_fence_recycle_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_inventory_manifest_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_inventory_manifest_status();
    let enabled = lertiva_bridge::grafana_audit_inventory_manifest_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"manifest_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_prefix":"{}","env_manifest_key":"{}"}}"#,
            enabled,
            st.manifest_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_prefix,
            st.env_manifest_key
        ),
    )
}

fn branch_drift_datadog_events_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_datadog_events_status();
    let enabled = lertiva_bridge::branch_drift_datadog_events_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_semaphore_pool_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL","tauri_command":"stage_osr_gpu_vk_present_semaphore_pool_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_restore_point_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_restore_point_status();
    let enabled = lertiva_bridge::grafana_audit_restore_point_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_restore_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_restore_key
        ),
    )
}

fn branch_drift_newrelic_events_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_newrelic_events_status();
    let enabled = lertiva_bridge::branch_drift_newrelic_events_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_shared_image_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE","tauri_command":"stage_osr_gpu_vk_present_shared_image_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_worm_lock_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_worm_lock_status();
    let enabled = lertiva_bridge::grafana_audit_worm_lock_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_worm_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_worm_key
        ),
    )
}

fn branch_drift_azure_monitor_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_azure_monitor_status();
    let enabled = lertiva_bridge::branch_drift_azure_monitor_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_compositor_layer_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER","tauri_command":"stage_osr_gpu_vk_present_compositor_layer_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_bucket_policy_lock_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_bucket_policy_lock_status();
    let enabled = lertiva_bridge::grafana_audit_bucket_policy_lock_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_prefix":"{}","env_policy_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_prefix,
            st.env_policy_key
        ),
    )
}

fn branch_drift_dynatrace_events_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_dynatrace_events_status();
    let enabled = lertiva_bridge::branch_drift_dynatrace_events_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_hdr_metadata_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_HDR_METADATA","tauri_command":"stage_osr_gpu_vk_present_hdr_metadata_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_encryption_default_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_encryption_default_status();
    let enabled = lertiva_bridge::grafana_audit_encryption_default_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"apply_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","encryption_mode":"{}","env_encryption_key":"{}"}}"#,
            enabled,
            st.apply_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.encryption_mode,
            st.env_encryption_key
        ),
    )
}

fn branch_drift_sumo_logic_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_sumo_logic_status();
    let enabled = lertiva_bridge::branch_drift_sumo_logic_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_color_space_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE","tauri_command":"stage_osr_gpu_vk_present_color_space_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_inventory_verify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_inventory_verify_status();
    let enabled = lertiva_bridge::grafana_audit_inventory_verify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"verify_script":"{}","verify_runner_script":"{}","doc_path":"{}","example_path":"{}","manifest_example_path":"{}","env_verify_key":"{}"}}"#,
            enabled,
            st.verify_script,
            st.verify_runner_script,
            st.doc_path,
            st.example_path,
            st.manifest_example_path,
            st.env_verify_key
        ),
    )
}

fn branch_drift_victorops_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_victorops_status();
    let enabled = lertiva_bridge::branch_drift_victorops_route_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_gamma_ramp_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP","tauri_command":"stage_osr_gpu_vk_present_gamma_ramp_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_access_log_ship_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_access_log_ship_status();
    let enabled = lertiva_bridge::grafana_audit_access_log_ship_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"ship_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","log_prefix":"{}","env_ship_key":"{}"}}"#,
            enabled,
            st.ship_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.log_prefix,
            st.env_ship_key
        ),
    )
}

fn branch_drift_xmatters_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_xmatters_status();
    let enabled = lertiva_bridge::branch_drift_xmatters_route_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_eotf_curve_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE","tauri_command":"stage_osr_gpu_vk_present_eotf_curve_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_multipart_upload_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_multipart_upload_status();
    let enabled = lertiva_bridge::grafana_audit_multipart_upload_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"upload_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_upload_key":"{}"}}"#,
            enabled,
            st.upload_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_upload_key
        ),
    )
}

fn branch_drift_servicenow_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_servicenow_status();
    let enabled = lertiva_bridge::branch_drift_servicenow_webhook_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_tonemap_lut_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT","tauri_command":"stage_osr_gpu_vk_present_tonemap_lut_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_checksum_manifest_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_checksum_manifest_status();
    let enabled = lertiva_bridge::grafana_audit_checksum_manifest_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"manifest_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_manifest_key":"{}"}}"#,
            enabled,
            st.manifest_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_manifest_key
        ),
    )
}

fn branch_drift_jira_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_jira_status();
    let enabled = lertiva_bridge::branch_drift_jira_issue_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_wide_gamut_matrix_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX","tauri_command":"stage_osr_gpu_vk_present_wide_gamut_matrix_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_event_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_event_notify_status();
    let enabled = lertiva_bridge::grafana_audit_event_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","topic_arn":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.topic_arn,
            st.env_notify_key
        ),
    )
}

fn branch_drift_linear_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_linear_status();
    let enabled = lertiva_bridge::branch_drift_linear_webhook_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_chromatic_adaptation_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION","tauri_command":"stage_osr_gpu_vk_present_chromatic_adaptation_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_glacier_restore_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_glacier_restore_notify_status();
    let enabled = lertiva_bridge::grafana_audit_glacier_restore_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_gitlab_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_gitlab_status();
    let enabled = lertiva_bridge::branch_drift_gitlab_issue_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_white_point_trim_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM","tauri_command":"stage_osr_gpu_vk_present_white_point_trim_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_replicate_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_replicate_notify_status();
    let enabled = lertiva_bridge::grafana_audit_replicate_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_azure_devops_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_azure_devops_status();
    let enabled = lertiva_bridge::branch_drift_azure_devops_work_item_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_contrast_reserve_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE","tauri_command":"stage_osr_gpu_vk_present_contrast_reserve_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_inventory_delivery_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_inventory_delivery_notify_status();
    let enabled = lertiva_bridge::grafana_audit_inventory_delivery_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_opsgenie_escalation_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_opsgenie_escalation_status();
    let enabled = lertiva_bridge::branch_drift_opsgenie_escalation_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_perceptual_quantizer_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER","tauri_command":"stage_osr_gpu_vk_present_perceptual_quantizer_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_legal_hold_release_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_legal_hold_release_notify_status();
    let enabled = lertiva_bridge::grafana_audit_legal_hold_release_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_newrelic_issue_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_newrelic_issue_status();
    let enabled = lertiva_bridge::branch_drift_newrelic_issue_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_hlg_ootf_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_HLG_OOTF","tauri_command":"stage_osr_gpu_vk_present_hlg_ootf_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_mfa_delete_complete_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_mfa_delete_complete_notify_status();
    let enabled = lertiva_bridge::grafana_audit_mfa_delete_complete_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_pagerduty_schedule_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_pagerduty_schedule_status();
    let enabled = lertiva_bridge::branch_drift_pagerduty_schedule_override_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_sdr_fallback_curve_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE","tauri_command":"stage_osr_gpu_vk_present_sdr_fallback_curve_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_worm_lock_complete_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_worm_lock_complete_notify_status();
    let enabled = lertiva_bridge::grafana_audit_worm_lock_complete_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_statuspage_component_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_statuspage_component_status();
    let enabled = lertiva_bridge::branch_drift_statuspage_component_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_display_mapping_lut_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT","tauri_command":"stage_osr_gpu_vk_present_display_mapping_lut_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_checksum_manifest_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_checksum_manifest_notify_status();
    let enabled = lertiva_bridge::grafana_audit_checksum_manifest_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_victorops_timeline_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_victorops_timeline_status();
    let enabled = lertiva_bridge::branch_drift_victorops_timeline_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_metadata_embed_tag_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG","tauri_command":"stage_osr_gpu_vk_present_metadata_embed_tag_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_presign_expiry_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_presign_expiry_notify_status();
    let enabled = lertiva_bridge::grafana_audit_presign_expiry_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_xmatters_note_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_xmatters_note_status();
    let enabled = lertiva_bridge::branch_drift_xmatters_bridge_note_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_frame_stamp_hash_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH","tauri_command":"stage_osr_gpu_vk_present_frame_stamp_hash_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_ship_completion_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_ship_completion_notify_status();
    let enabled = lertiva_bridge::grafana_audit_ship_completion_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_servicenow_catalog_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_servicenow_catalog_status();
    let enabled = lertiva_bridge::branch_drift_servicenow_catalog_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_overlay_blend_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND","tauri_command":"stage_osr_gpu_vk_present_overlay_blend_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_replication_lag_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_replication_lag_notify_status();
    let enabled = lertiva_bridge::grafana_audit_replication_lag_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_splunk_saved_search_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_splunk_saved_search_status();
    let enabled = lertiva_bridge::branch_drift_splunk_saved_search_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_damage_region_clip_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP","tauri_command":"stage_osr_gpu_vk_present_damage_region_clip_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_inventory_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_inventory_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_inventory_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_datadog_monitor_mute_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_datadog_monitor_mute_status();
    let enabled = lertiva_bridge::branch_drift_datadog_monitor_mute_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_hdr_static_metadata_block_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK","tauri_command":"stage_osr_gpu_vk_present_hdr_static_metadata_block_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_legal_hold_pending_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_legal_hold_pending_notify_status();
    let enabled = lertiva_bridge::grafana_audit_legal_hold_pending_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn grafana_audit_legal_hold_pending_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_legal_hold_pending_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_legal_hold_pending_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_newrelic_deployment_marker_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_newrelic_deployment_marker_status();
    let enabled = lertiva_bridge::branch_drift_newrelic_deployment_marker_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_wait_idle_barrier_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER","tauri_command":"stage_osr_gpu_vk_present_wait_idle_barrier_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_restore_point_expiry_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_restore_point_expiry_notify_status();
    let enabled = lertiva_bridge::grafana_audit_restore_point_expiry_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_incidentio_timeline_note_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_incidentio_timeline_note_status();
    let enabled = lertiva_bridge::branch_drift_incidentio_timeline_note_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_fence_recycle_batch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH","tauri_command":"stage_osr_gpu_vk_present_fence_recycle_batch_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_glacier_archive_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_glacier_archive_notify_status();
    let enabled = lertiva_bridge::grafana_audit_glacier_archive_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_zenduty_oncall_override_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_zenduty_oncall_override_status();
    let enabled = lertiva_bridge::branch_drift_zenduty_oncall_override_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_semaphore_pool_warmup_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP","tauri_command":"stage_osr_gpu_vk_present_semaphore_pool_warmup_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_worm_lock_pending_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_worm_lock_pending_notify_status();
    let enabled = lertiva_bridge::grafana_audit_worm_lock_pending_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_linear_label_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_linear_label_sync_status();
    let enabled = lertiva_bridge::branch_drift_linear_label_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_shared_image_handoff_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF","tauri_command":"stage_osr_gpu_vk_present_shared_image_handoff_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_mfa_delete_pending_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_mfa_delete_pending_notify_status();
    let enabled = lertiva_bridge::grafana_audit_mfa_delete_pending_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_jira_component_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_jira_component_sync_status();
    let enabled = lertiva_bridge::branch_drift_jira_component_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_compositor_layer_submit_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT","tauri_command":"stage_osr_gpu_vk_present_compositor_layer_submit_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_checksum_manifest_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_checksum_manifest_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_checksum_manifest_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_gitlab_mr_label_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_gitlab_mr_label_sync_status();
    let enabled = lertiva_bridge::branch_drift_gitlab_mr_label_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_frame_latch_signal_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL","tauri_command":"stage_osr_gpu_vk_present_frame_latch_signal_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_presign_expiry_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_presign_expiry_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_presign_expiry_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_azure_devops_work_item_label_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_azure_devops_work_item_label_sync_status();
    let enabled = lertiva_bridge::branch_drift_azure_devops_work_item_label_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_display_refresh_tick_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK","tauri_command":"stage_osr_gpu_vk_present_display_refresh_tick_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_ship_completion_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_ship_completion_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_ship_completion_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_dynatrace_event_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_dynatrace_event_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_dynatrace_event_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_vsync_arm_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM","tauri_command":"stage_osr_gpu_vk_present_vsync_arm_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_replication_lag_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_replication_lag_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_replication_lag_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_splunk_saved_search_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_splunk_saved_search_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_splunk_saved_search_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_swapchain_retire_handshake_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE","tauri_command":"stage_osr_gpu_vk_present_swapchain_retire_handshake_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_inventory_delivery_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_inventory_delivery_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_inventory_delivery_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_datadog_monitor_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_datadog_monitor_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_datadog_monitor_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_queue_drain_fence_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE","tauri_command":"stage_osr_gpu_vk_present_queue_drain_fence_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_access_log_gap_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_access_log_gap_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_access_log_gap_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_sumo_logic_event_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_sumo_logic_event_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_sumo_logic_event_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_queue_flush_barrier_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER","tauri_command":"stage_osr_gpu_vk_present_queue_flush_barrier_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_access_log_ship_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_access_log_ship_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_access_log_ship_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_victorops_timeline_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_victorops_timeline_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_victorops_timeline_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_queue_idle_signal_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL","tauri_command":"stage_osr_gpu_vk_present_queue_idle_signal_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_event_notify_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_event_notify_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_event_notify_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_xmatters_note_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_xmatters_note_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_xmatters_note_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_queue_completion_fence_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE","tauri_command":"stage_osr_gpu_vk_present_queue_completion_fence_view"}}"#,
            enabled
        ),
    )
}

fn grafana_audit_replicate_notify_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_replicate_notify_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_replicate_notify_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_servicenow_catalog_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_servicenow_catalog_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_servicenow_catalog_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_queue_teardown_signal_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL","tauri_command":"stage_osr_gpu_vk_present_queue_teardown_signal_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_reset_barrier_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER","tauri_command":"stage_osr_gpu_vk_present_queue_reset_barrier_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_reinit_handshake_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE","tauri_command":"stage_osr_gpu_vk_present_queue_reinit_handshake_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_warm_resume_signal_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL","tauri_command":"stage_osr_gpu_vk_present_queue_warm_resume_signal_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_device_relink_fence_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE","tauri_command":"stage_osr_gpu_vk_present_queue_device_relink_fence_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_submit_relink_handshake_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE","tauri_command":"stage_osr_gpu_vk_present_queue_submit_relink_handshake_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_present_resubmit_gate_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE","tauri_command":"stage_osr_gpu_vk_present_queue_present_resubmit_gate_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_vsync_rearm_latch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH","tauri_command":"stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_swapchain_tick_align_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN","tauri_command":"stage_osr_gpu_vk_present_queue_swapchain_tick_align_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_frame_pacing_latch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH","tauri_command":"stage_osr_gpu_vk_present_queue_frame_pacing_latch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_display_phase_lock_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK","tauri_command":"stage_osr_gpu_vk_present_queue_display_phase_lock_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_refresh_cadence_gate_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE","tauri_command":"stage_osr_gpu_vk_present_queue_refresh_cadence_gate_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_compositor_yield_gate_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE","tauri_command":"stage_osr_gpu_vk_present_queue_compositor_yield_gate_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_submit_throttle_gate_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE","tauri_command":"stage_osr_gpu_vk_present_queue_submit_throttle_gate_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_retire_defer_gate_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE","tauri_command":"stage_osr_gpu_vk_present_queue_retire_defer_gate_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_swapchain_recycle_defer_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER","tauri_command":"stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_present_idle_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_present_idle_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_flush_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_flush_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_drain_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_drain_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_warmup_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_warmup_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_barrier_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_barrier_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_completion_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_completion_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_signal_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_signal_stretch_view"}}"#,
            enabled
        ),
    )
}

fn branch_drift_jira_component_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_jira_component_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_jira_component_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn vulkan_present_queue_teardown_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_teardown_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_reset_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_reset_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_reinit_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_reinit_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_device_relink_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_device_relink_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_warm_resume_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_warm_resume_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_submit_relink_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_submit_relink_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_present_resubmit_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_present_resubmit_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_compositor_yield_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_refresh_cadence_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_submit_throttle_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_display_phase_lock_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_frame_pacing_latch_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_swapchain_tick_align_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_vsync_rearm_latch_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view"}}"#,
            enabled
        ),
    )
}

fn vulkan_present_queue_present_resubmit_gate_stretch_route() -> (u16, String) {
    let enabled = std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    (
        200,
        format!(
            r#"{{"enabled":{},"env_key":"LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH","tauri_command":"stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view"}}"#,
            enabled
        ),
    )
}

fn branch_drift_dynatrace_deployment_marker_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_dynatrace_deployment_marker_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_dynatrace_deployment_marker_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn branch_drift_gitlab_mr_label_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_gitlab_mr_label_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_gitlab_mr_label_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn grafana_audit_presign_get_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_presign_get_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_presign_get_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn grafana_audit_restore_point_expiry_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_restore_point_expiry_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_restore_point_expiry_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn grafana_audit_glacier_restore_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_glacier_restore_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_glacier_restore_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn grafana_audit_glacier_archive_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_glacier_archive_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_glacier_archive_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_pagerduty_schedule_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_pagerduty_schedule_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_pagerduty_schedule_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn grafana_audit_multipart_upload_stale_notify_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_audit_multipart_upload_stale_notify_status();
    let enabled = lertiva_bridge::grafana_audit_multipart_upload_stale_notify_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"notify_script":"{}","verify_script":"{}","doc_path":"{}","example_path":"{}","object_key":"{}","env_notify_key":"{}"}}"#,
            enabled,
            st.notify_script,
            st.verify_script,
            st.doc_path,
            st.example_path,
            st.object_key,
            st.env_notify_key
        ),
    )
}

fn branch_drift_opsgenie_escalation_tag_sync_route() -> (u16, String) {
    let st = lertiva_bridge::branch_drift_opsgenie_escalation_tag_sync_status();
    let enabled = lertiva_bridge::branch_drift_opsgenie_escalation_tag_sync_enabled();
    (
        200,
        format!(
            r#"{{"enabled":{},"bridge_script":"{}","verify_script":"{}","example_path":"{}","doc_path":"{}","env_bridge_key":"{}"}}"#,
            enabled,
            st.bridge_script,
            st.verify_script,
            st.example_path,
            st.doc_path,
            st.env_bridge_key
        ),
    )
}

fn grafana_contact_provision_route() -> (u16, String) {
    let plan = lertiva_bridge::grafana_contact_provision_plan();
    if !plan.enabled {
        return (
            503,
            r#"{"error":"set LERTIVAINT_GRAFANA_CONTACT_API=1"}"#.into(),
        );
    }
    let url = plan
        .provision_url
        .as_deref()
        .unwrap_or("")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    (
        200,
        format!(
            r#"{{"api_method":"{}","api_path":"{}","example_path":"{}","provision_url":"{url}","apply_script":"{}","apply_ready":{}}}"#,
            plan.api_method, plan.api_path, plan.example_path, plan.apply_script, plan.apply_ready
        ),
    )
}

fn grafana_alert_channels_route() -> (u16, String) {
    let st = lertiva_bridge::grafana_alert_channels_status();
    if !st.enabled {
        return (
            503,
            r#"{"error":"set LERTIVAINT_GRAFANA_ALERT_CHANNELS=1"}"#.into(),
        );
    }
    let channels = st
        .channels
        .iter()
        .map(|c| format!(r#""{}""#, c.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect::<Vec<_>>()
        .join(",");
    (
        200,
        format!(
            r#"{{"enabled":true,"channels":[{channels}],"rules_path":"{}"}}"#,
            st.rules_path
        ),
    )
}

fn deploy_profile_status_route() -> (u16, String) {
    let st = lertiva_bridge::deploy_renderer_profile_status();
    let env = st
        .deploy_env
        .as_deref()
        .unwrap_or("")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    (
        200,
        format!(
            r#"{{"profile":"{}","catalog_match":{},"source":"{}","deploy_env":"{env}"}}"#,
            st.profile.replace('\\', "\\\\").replace('"', "\\\""),
            st.catalog_match,
            st.source
        ),
    )
}

fn grafana_cloud_status_route() -> (u16, String) {
    if !lertiva_bridge::grafana_cloud_export_enabled() {
        return (
            503,
            r#"{"error":"set LERTIVAINT_GRAFANA_CLOUD_EXPORT=1"}"#.into(),
        );
    }
    let hint = lertiva_bridge::grafana_cloud_export_hint();
    let stack = hint
        .stack_slug
        .as_deref()
        .unwrap_or("")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let prom = hint
        .remote_write_url
        .as_deref()
        .unwrap_or("")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    (
        200,
        format!(
            r#"{{"dashboard_path":"{}","prometheus_scrape_path":"{}","stack_slug":"{stack}","remote_write_url":"{prom}"}}"#,
            hint.dashboard_path, hint.prometheus_scrape_path
        ),
    )
}

fn renderer_profile_status_route() -> (u16, String) {
    let st = lertiva_bridge::production_renderer_profile_status();
    (
        200,
        format!(
            r#"{{"profile":"{}","catalog_match":{},"osr_e2e_metrics":{}}}"#,
            st.profile.replace('\\', "\\\\").replace('"', "\\\""),
            st.catalog_match,
            st.osr_e2e_metrics
        ),
    )
}

fn osr_e2e_prometheus_route() -> (u16, String) {
    if !lertiva_bridge::osr_e2e_metrics_enabled() {
        return (
            503,
            "# lertivaint metrics disabled; set LERTIVAINT_OSR_E2E_METRICS=1\n".into(),
        );
    }
    (200, lertiva_bridge::osr_e2e_prometheus_text())
}

fn osr_e2e_metrics_route() -> (u16, String) {
    if !lertiva_bridge::osr_e2e_metrics_enabled() {
        return (
            503,
            r#"{"error":"set LERTIVAINT_OSR_E2E_METRICS=1"}"#.into(),
        );
    }
    let snap = lertiva_bridge::osr_e2e_metrics_snapshot();
    let label = snap
        .last_e2e_label
        .as_deref()
        .unwrap_or("")
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    (
        200,
        format!(
            r#"{{"sigv4_presign_e2e_count":{},"e2e_wired_spike_count":{},"last_e2e_label":"{label}"}}"#,
            snap.sigv4_presign_e2e_count, snap.e2e_wired_spike_count
        ),
    )
}

fn query_param(url: &str, key: &str) -> Option<String> {
    let q = url.split('?').nth(1)?;
    for part in q.split('&') {
        let mut kv = part.splitn(2, '=');
        if kv.next()? == key {
            return kv.next().map(|v| v.to_string());
        }
    }
    None
}

fn append_paging_query(base: &str, url: &str) -> String {
    let extra: Vec<String> = ["offset", "limit"]
        .iter()
        .filter_map(|k| query_param(url, k).map(|v| format!("{k}={v}")))
        .collect();
    if extra.is_empty() {
        return base.into();
    }
    let q = extra.join("&");
    if base.contains('?') {
        format!("{base}&{q}")
    } else {
        format!("{base}?{q}")
    }
}

fn zip_preview(url: &str) -> (u16, String) {
    let archive = query_param(url, "archive");
    let Some(archive) = archive else {
        return (400, r#"{"error":"missing archive"}"#.into());
    };
    if !guard::safe_query_value(&archive) {
        return (400, r#"{"error":"invalid archive"}"#.into());
    }
    let raw = append_paging_query(&format!("lertiva://zip/preview/{archive}"), url);
    let Ok(parsed) = parse_lertiva_url(&raw) else {
        return (400, r#"{"error":"bad archive"}"#.into());
    };
    match ZipIntegration.handle(&LertivaRequest { url: parsed }) {
        Ok(r) => (200, r.preview_json),
        Err(e) => (500, format!(r#"{{"error":"{e}"}}"#)),
    }
}

fn arc_preview(url: &str) -> (u16, String) {
    let route = query_param(url, "route").unwrap_or_else(|| "graph".into());
    if !guard::safe_query_value(&route) {
        return (400, r#"{"error":"invalid route"}"#.into());
    }
    let raw = append_paging_query(&format!("lertiva://arc/{route}"), url);
    let Ok(parsed) = parse_lertiva_url(&raw) else {
        return (400, r#"{"error":"bad route"}"#.into());
    };
    match ArcIntegration.handle(&LertivaRequest { url: parsed }) {
        Ok(r) => (200, r.preview_json),
        Err(e) => (500, format!(r#"{{"error":"{e}"}}"#)),
    }
}

fn page_preview(doc: Option<String>) -> (u16, String) {
    let doc = doc.unwrap_or_else(|| "42".into());
    if !guard::safe_query_value(&doc) {
        return (400, r#"{"error":"invalid doc"}"#.into());
    }
    let raw = format!("lertiva://page/edit?doc={doc}");
    let Ok(parsed) = parse_lertiva_url(&raw) else {
        return (400, r#"{"error":"bad doc"}"#.into());
    };
    match PageIntegration.handle(&LertivaRequest { url: parsed }) {
        Ok(r) => (200, r.preview_json),
        Err(e) => (500, format!(r#"{{"error":"{e}"}}"#)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn health_ok() {
        let (code, _) = handle("/health", "GET");
        assert_eq!(code, 200);
    }

    #[test]
    fn osr_e2e_metrics_route_when_enabled() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_OSR_E2E_METRICS", "1");
        lertiva_core::osr_e2e_metrics::record_e2e_wired_spike("test_wired");
        let (code, body) = handle("/v1/metrics/osr-e2e", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("e2e_wired_spike_count"));
        std::env::remove_var("LERTIVAINT_OSR_E2E_METRICS");
    }

    #[test]
    fn grafana_contact_schedule_http() {
        let (code, body) = handle("/v1/status/grafana-contact-schedule", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("grafana-contact-schedule.yml"));
    }

    #[test]
    fn branch_protection_link_http() {
        let (code, body) = handle("/v1/status/branch-protection-link", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("branch-protection-environment-link.json"));
    }

    #[test]
    fn vulkan_dlsym_status_http() {
        std::env::set_var("LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR", "1");
        let (code, body) = handle("/v1/status/vulkan-dlsym", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR");
    }

    #[test]
    fn vulkan_dispatch_status_http() {
        std::env::set_var("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR", "1");
        let (code, body) = handle("/v1/status/vulkan-dispatch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR");
    }

    #[test]
    fn grafana_org_secrets_http() {
        let (code, body) = handle("/v1/status/grafana-org-secrets", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("LERTIVAINT_GRAFANA_CONTACT_API_URL"));
    }

    #[test]
    fn github_branch_protection_http() {
        let (code, body) = handle("/v1/status/github-branch-protection", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-github-branch-protection.mjs"));
    }

    #[test]
    fn grafana_org_apply_gate_http() {
        std::env::set_var("LERTIVAINT_GRAFANA_ORG_APPLY_GATE", "1");
        let (code, body) = handle("/v1/status/grafana-org-apply-gate", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_GRAFANA_ORG_APPLY_GATE");
    }

    #[test]
    fn github_pat_scope_http() {
        let (code, body) = handle("/v1/status/github-pat-scope", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("audit-github-pat-scope.mjs"));
    }

    #[test]
    fn grafana_apply_audit_http() {
        let (code, body) = handle("/v1/status/grafana-apply-audit", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("export-grafana-apply-audit.mjs"));
    }

    #[test]
    fn vulkan_present_sync_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SYNC", "1");
        let (code, body) = handle("/v1/status/vulkan-present-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SYNC");
    }

    #[test]
    fn vulkan_acquire_next_image_http() {
        std::env::set_var("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE", "1");
        let (code, body) = handle("/v1/status/vulkan-acquire-next-image", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE");
    }

    #[test]
    fn grafana_audit_ship_http() {
        let (code, body) = handle("/v1/status/grafana-audit-ship", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("ship-grafana-apply-audit.mjs"));
    }

    #[test]
    fn branch_protection_drift_http() {
        let (code, body) = handle("/v1/status/branch-protection-drift", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("detect-branch-protection-drift.mjs"));
    }

    #[test]
    fn vulkan_wsi_surface_http() {
        std::env::set_var("LERTIVAINT_VULKAN_WSI_SURFACE", "1");
        let (code, body) = handle("/v1/status/vulkan-wsi-surface", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_WSI_SURFACE");
    }

    #[test]
    fn grafana_audit_sigv4_put_http() {
        let (code, body) = handle("/v1/status/grafana-audit-sigv4-put", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("put-grafana-audit-sigv4.mjs"));
    }

    #[test]
    fn branch_drift_grafana_alert_http() {
        let (code, body) = handle("/v1/status/branch-drift-grafana-alert", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-branch-drift-grafana-alert.mjs"));
    }

    #[test]
    fn vulkan_swapchain_extent_http() {
        std::env::set_var("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT", "1");
        let (code, body) = handle("/v1/status/vulkan-swapchain-extent", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT");
    }

    #[test]
    fn grafana_audit_presign_get_http() {
        let (code, body) = handle("/v1/status/grafana-audit-presign-get", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("presign-get-grafana-audit.mjs"));
    }

    #[test]
    fn branch_drift_slack_webhook_http() {
        let (code, body) = handle("/v1/status/branch-drift-slack-webhook", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-branch-drift-slack.mjs"));
    }

    #[test]
    fn vulkan_swapchain_image_count_http() {
        std::env::set_var("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT", "1");
        let (code, body) = handle("/v1/status/vulkan-swapchain-image-count", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT");
    }

    #[test]
    fn grafana_audit_lifecycle_tag_http() {
        let (code, body) = handle("/v1/status/grafana-audit-lifecycle-tag", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("tag-grafana-audit-lifecycle.mjs"));
    }

    #[test]
    fn branch_drift_pagerduty_http() {
        let (code, body) = handle("/v1/status/branch-drift-pagerduty", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("route-branch-drift-pagerduty.mjs"));
    }

    #[test]
    fn vulkan_swapchain_recreate_http() {
        std::env::set_var("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE", "1");
        let (code, body) = handle("/v1/status/vulkan-swapchain-recreate", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE");
    }

    #[test]
    fn grafana_audit_object_version_http() {
        let (code, body) = handle("/v1/status/grafana-audit-object-version", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("version-grafana-audit-object.mjs"));
    }

    #[test]
    fn branch_drift_opsgenie_http() {
        let (code, body) = handle("/v1/status/branch-drift-opsgenie", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-opsgenie.mjs"));
    }

    #[test]
    fn vulkan_present_region_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_REGION", "1");
        let (code, body) = handle("/v1/status/vulkan-present-region", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_REGION");
    }

    #[test]
    fn grafana_audit_glacier_http() {
        let (code, body) = handle("/v1/status/grafana-audit-glacier", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("transition-grafana-audit-glacier.mjs"));
    }

    #[test]
    fn branch_drift_statuspage_http() {
        let (code, body) = handle("/v1/status/branch-drift-statuspage", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("update-branch-drift-statuspage.mjs"));
    }

    #[test]
    fn vulkan_present_timing_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_TIMING", "1");
        let (code, body) = handle("/v1/status/vulkan-present-timing", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_TIMING");
    }

    #[test]
    fn grafana_audit_legal_hold_http() {
        let (code, body) = handle("/v1/status/grafana-audit-legal-hold", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-legal-hold.mjs"));
    }

    #[test]
    fn branch_drift_incidentio_http() {
        let (code, body) = handle("/v1/status/branch-drift-incidentio", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-incidentio.mjs"));
    }

    #[test]
    fn vulkan_present_mode_fifo_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO", "1");
        let (code, body) = handle("/v1/status/vulkan-present-mode-fifo", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO");
    }

    #[test]
    fn grafana_audit_mfa_delete_lock_http() {
        let (code, body) = handle("/v1/status/grafana-audit-mfa-delete-lock", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-mfa-delete-lock.mjs"));
    }

    #[test]
    fn branch_drift_zenduty_http() {
        let (code, body) = handle("/v1/status/branch-drift-zenduty", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-zenduty.mjs"));
    }

    #[test]
    fn vulkan_present_wait_idle_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-wait-idle", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE");
    }

    #[test]
    fn grafana_audit_replication_lock_http() {
        let (code, body) = handle("/v1/status/grafana-audit-replication-lock", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-replication-lock.mjs"));
    }

    #[test]
    fn branch_drift_splunk_hec_http() {
        let (code, body) = handle("/v1/status/branch-drift-splunk-hec", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-splunk-hec.mjs"));
    }

    #[test]
    fn vulkan_present_fence_recycle_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-fence-recycle", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE");
    }

    #[test]
    fn grafana_audit_inventory_manifest_http() {
        let (code, body) = handle("/v1/status/grafana-audit-inventory-manifest", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("manifest-grafana-audit-inventory.mjs"));
    }

    #[test]
    fn branch_drift_datadog_events_http() {
        let (code, body) = handle("/v1/status/branch-drift-datadog-events", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-datadog-events.mjs"));
    }

    #[test]
    fn vulkan_present_semaphore_pool_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL", "1");
        let (code, body) = handle("/v1/status/vulkan-present-semaphore-pool", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL");
    }

    #[test]
    fn grafana_audit_restore_point_http() {
        let (code, body) = handle("/v1/status/grafana-audit-restore-point", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-restore-point.mjs"));
    }

    #[test]
    fn branch_drift_newrelic_events_http() {
        let (code, body) = handle("/v1/status/branch-drift-newrelic-events", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-newrelic-events.mjs"));
    }

    #[test]
    fn vulkan_present_shared_image_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-shared-image", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE");
    }

    #[test]
    fn grafana_audit_worm_lock_http() {
        let (code, body) = handle("/v1/status/grafana-audit-worm-lock", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-worm-lock.mjs"));
    }

    #[test]
    fn branch_drift_azure_monitor_http() {
        let (code, body) = handle("/v1/status/branch-drift-azure-monitor", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-azure-monitor.mjs"));
    }

    #[test]
    fn vulkan_present_compositor_layer_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER", "1");
        let (code, body) = handle("/v1/status/vulkan-present-compositor-layer", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER");
    }

    #[test]
    fn grafana_audit_bucket_policy_lock_http() {
        let (code, body) = handle("/v1/status/grafana-audit-bucket-policy-lock", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-bucket-policy-lock.mjs"));
    }

    #[test]
    fn branch_drift_dynatrace_events_http() {
        let (code, body) = handle("/v1/status/branch-drift-dynatrace-events", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-dynatrace-events.mjs"));
    }

    #[test]
    fn vulkan_present_hdr_metadata_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA", "1");
        let (code, body) = handle("/v1/status/vulkan-present-hdr-metadata", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA");
    }

    #[test]
    fn grafana_audit_encryption_default_http() {
        let (code, body) = handle("/v1/status/grafana-audit-encryption-default", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("apply-grafana-audit-encryption-default.mjs"));
    }

    #[test]
    fn branch_drift_sumo_logic_http() {
        let (code, body) = handle("/v1/status/branch-drift-sumo-logic", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-sumo-logic.mjs"));
    }

    #[test]
    fn vulkan_present_color_space_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-color-space", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE");
    }

    #[test]
    fn grafana_audit_inventory_verify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-inventory-verify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("run-grafana-audit-inventory-verify.mjs"));
    }

    #[test]
    fn branch_drift_victorops_http() {
        let (code, body) = handle("/v1/status/branch-drift-victorops", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-victorops.mjs"));
    }

    #[test]
    fn vulkan_present_gamma_ramp_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP", "1");
        let (code, body) = handle("/v1/status/vulkan-present-gamma-ramp", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP");
    }

    #[test]
    fn grafana_audit_access_log_ship_http() {
        let (code, body) = handle("/v1/status/grafana-audit-access-log-ship", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("ship-grafana-audit-access-log.mjs"));
    }

    #[test]
    fn branch_drift_xmatters_http() {
        let (code, body) = handle("/v1/status/branch-drift-xmatters", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-xmatters.mjs"));
    }

    #[test]
    fn vulkan_present_eotf_curve_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-eotf-curve", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE");
    }

    #[test]
    fn grafana_audit_multipart_upload_http() {
        let (code, body) = handle("/v1/status/grafana-audit-multipart-upload", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("upload-grafana-audit-multipart.mjs"));
    }

    #[test]
    fn branch_drift_servicenow_http() {
        let (code, body) = handle("/v1/status/branch-drift-servicenow", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-servicenow.mjs"));
    }

    #[test]
    fn vulkan_present_tonemap_lut_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT", "1");
        let (code, body) = handle("/v1/status/vulkan-present-tonemap-lut", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT");
    }

    #[test]
    fn grafana_audit_checksum_manifest_http() {
        let (code, body) = handle("/v1/status/grafana-audit-checksum-manifest", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("manifest-grafana-audit-checksum.mjs"));
    }

    #[test]
    fn branch_drift_jira_http() {
        let (code, body) = handle("/v1/status/branch-drift-jira", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-jira.mjs"));
    }

    #[test]
    fn vulkan_present_wide_gamut_matrix_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX", "1");
        let (code, body) = handle("/v1/status/vulkan-present-wide-gamut-matrix", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX");
    }

    #[test]
    fn grafana_audit_event_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-event-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-event.mjs"));
    }

    #[test]
    fn branch_drift_linear_http() {
        let (code, body) = handle("/v1/status/branch-drift-linear", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-linear.mjs"));
    }

    #[test]
    fn vulkan_present_chromatic_adaptation_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION", "1");
        let (code, body) = handle("/v1/status/vulkan-present-chromatic-adaptation", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION");
    }

    #[test]
    fn grafana_audit_glacier_restore_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-glacier-restore-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-glacier-restore.mjs"));
    }

    #[test]
    fn branch_drift_gitlab_http() {
        let (code, body) = handle("/v1/status/branch-drift-gitlab", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-gitlab.mjs"));
    }

    #[test]
    fn vulkan_present_white_point_trim_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM", "1");
        let (code, body) = handle("/v1/status/vulkan-present-white-point-trim", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM");
    }

    #[test]
    fn grafana_audit_replicate_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-replicate-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-replicate.mjs"));
    }

    #[test]
    fn branch_drift_azure_devops_http() {
        let (code, body) = handle("/v1/status/branch-drift-azure-devops", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-azure-devops.mjs"));
    }

    #[test]
    fn vulkan_present_contrast_reserve_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-contrast-reserve", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE");
    }

    #[test]
    fn grafana_audit_inventory_delivery_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-inventory-delivery-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-inventory-delivery.mjs"));
    }

    #[test]
    fn branch_drift_opsgenie_escalation_http() {
        let (code, body) = handle("/v1/status/branch-drift-opsgenie-escalation", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-opsgenie-escalation.mjs"));
    }

    #[test]
    fn vulkan_present_perceptual_quantizer_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER", "1");
        let (code, body) = handle("/v1/status/vulkan-present-perceptual-quantizer", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER");
    }

    #[test]
    fn grafana_audit_legal_hold_release_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-legal-hold-release-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-legal-hold-release.mjs"));
    }

    #[test]
    fn branch_drift_newrelic_issue_http() {
        let (code, body) = handle("/v1/status/branch-drift-newrelic-issue", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-newrelic-issue.mjs"));
    }

    #[test]
    fn vulkan_present_hlg_ootf_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF", "1");
        let (code, body) = handle("/v1/status/vulkan-present-hlg-ootf", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF");
    }

    #[test]
    fn grafana_audit_mfa_delete_complete_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-mfa-delete-complete-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-mfa-delete-complete.mjs"));
    }

    #[test]
    fn branch_drift_pagerduty_schedule_http() {
        let (code, body) = handle("/v1/status/branch-drift-pagerduty-schedule", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-pagerduty-schedule.mjs"));
    }

    #[test]
    fn vulkan_present_sdr_fallback_curve_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-sdr-fallback-curve", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE");
    }

    #[test]
    fn grafana_audit_worm_lock_complete_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-worm-lock-complete-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-worm-lock-complete.mjs"));
    }

    #[test]
    fn branch_drift_statuspage_component_http() {
        let (code, body) = handle("/v1/status/branch-drift-statuspage-component", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-statuspage-component.mjs"));
    }

    #[test]
    fn vulkan_present_display_mapping_lut_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT", "1");
        let (code, body) = handle("/v1/status/vulkan-present-display-mapping-lut", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT");
    }

    #[test]
    fn grafana_audit_checksum_manifest_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-checksum-manifest-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-checksum-manifest.mjs"));
    }

    #[test]
    fn branch_drift_victorops_timeline_http() {
        let (code, body) = handle("/v1/status/branch-drift-victorops-timeline", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-victorops-timeline.mjs"));
    }

    #[test]
    fn vulkan_present_metadata_embed_tag_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG", "1");
        let (code, body) = handle("/v1/status/vulkan-present-metadata-embed-tag", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG");
    }

    #[test]
    fn grafana_audit_presign_expiry_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-presign-expiry-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-presign-expiry.mjs"));
    }

    #[test]
    fn branch_drift_xmatters_note_http() {
        let (code, body) = handle("/v1/status/branch-drift-xmatters-note", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-xmatters-note.mjs"));
    }

    #[test]
    fn vulkan_present_frame_stamp_hash_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-frame-stamp-hash", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH");
    }

    #[test]
    fn grafana_audit_ship_completion_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-ship-completion-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-ship-completion.mjs"));
    }

    #[test]
    fn branch_drift_servicenow_catalog_http() {
        let (code, body) = handle("/v1/status/branch-drift-servicenow-catalog", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-servicenow-catalog.mjs"));
    }

    #[test]
    fn vulkan_present_overlay_blend_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND", "1");
        let (code, body) = handle("/v1/status/vulkan-present-overlay-blend", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND");
    }

    #[test]
    fn grafana_audit_replication_lag_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-replication-lag-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-replication-lag.mjs"));
    }

    #[test]
    fn branch_drift_splunk_saved_search_http() {
        let (code, body) = handle("/v1/status/branch-drift-splunk-saved-search", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-splunk-saved-search.mjs"));
    }

    #[test]
    fn vulkan_present_damage_region_clip_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP", "1");
        let (code, body) = handle("/v1/status/vulkan-present-damage-region-clip", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP");
    }

    #[test]
    fn grafana_audit_inventory_stale_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-inventory-stale-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-inventory-stale.mjs"));
    }

    #[test]
    fn branch_drift_datadog_monitor_mute_http() {
        let (code, body) = handle("/v1/status/branch-drift-datadog-monitor-mute", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-datadog-monitor-mute.mjs"));
    }

    #[test]
    fn vulkan_present_hdr_static_metadata_block_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK", "1");
        let (code, body) = handle("/v1/status/vulkan-present-hdr-static-metadata-block", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK");
    }

    #[test]
    fn grafana_audit_legal_hold_pending_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-legal-hold-pending-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-legal-hold-pending.mjs"));
    }

    #[test]
    fn grafana_audit_legal_hold_pending_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-legal-hold-pending-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-legal-hold-pending-stale.mjs"));
    }

    #[test]
    fn branch_drift_newrelic_deployment_marker_http() {
        let (code, body) = handle("/v1/status/branch-drift-newrelic-deployment-marker", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-newrelic-deployment-marker.mjs"));
    }

    #[test]
    fn vulkan_present_wait_idle_barrier_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER", "1");
        let (code, body) = handle("/v1/status/vulkan-present-wait-idle-barrier", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER");
    }

    #[test]
    fn grafana_audit_restore_point_expiry_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-restore-point-expiry-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-restore-point-expiry.mjs"));
    }

    #[test]
    fn branch_drift_incidentio_timeline_note_http() {
        let (code, body) = handle("/v1/status/branch-drift-incidentio-timeline-note", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-incidentio-timeline-note.mjs"));
    }

    #[test]
    fn vulkan_present_fence_recycle_batch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-fence-recycle-batch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH");
    }

    #[test]
    fn grafana_audit_glacier_archive_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-glacier-archive-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-glacier-archive.mjs"));
    }

    #[test]
    fn branch_drift_zenduty_oncall_override_http() {
        let (code, body) = handle("/v1/status/branch-drift-zenduty-oncall-override", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-zenduty-oncall-override.mjs"));
    }

    #[test]
    fn vulkan_present_semaphore_pool_warmup_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP", "1");
        let (code, body) = handle("/v1/status/vulkan-present-semaphore-pool-warmup", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP");
    }

    #[test]
    fn grafana_audit_worm_lock_pending_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-worm-lock-pending-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-worm-lock-pending.mjs"));
    }

    #[test]
    fn branch_drift_linear_label_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-linear-label-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-linear-label-sync.mjs"));
    }

    #[test]
    fn vulkan_present_shared_image_handoff_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF", "1");
        let (code, body) = handle("/v1/status/vulkan-present-shared-image-handoff", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF");
    }

    #[test]
    fn grafana_audit_mfa_delete_pending_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-mfa-delete-pending-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-mfa-delete-pending.mjs"));
    }

    #[test]
    fn branch_drift_jira_component_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-jira-component-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-jira-component-sync.mjs"));
    }

    #[test]
    fn vulkan_present_compositor_layer_submit_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT", "1");
        let (code, body) = handle("/v1/status/vulkan-present-compositor-layer-submit", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT");
    }

    #[test]
    fn grafana_audit_checksum_manifest_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-checksum-manifest-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-checksum-manifest-stale.mjs"));
    }

    #[test]
    fn branch_drift_gitlab_mr_label_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-gitlab-mr-label-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-gitlab-mr-label-sync.mjs"));
    }

    #[test]
    fn vulkan_present_frame_latch_signal_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL", "1");
        let (code, body) = handle("/v1/status/vulkan-present-frame-latch-signal", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL");
    }

    #[test]
    fn grafana_audit_presign_expiry_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-presign-expiry-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-presign-expiry-stale.mjs"));
    }

    #[test]
    fn branch_drift_azure_devops_work_item_label_sync_http() {
        let (code, body) = handle(
            "/v1/status/branch-drift-azure-devops-work-item-label-sync",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-azure-devops-work-item-label-sync.mjs"));
    }

    #[test]
    fn vulkan_present_display_refresh_tick_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK", "1");
        let (code, body) = handle("/v1/status/vulkan-present-display-refresh-tick", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK");
    }

    #[test]
    fn grafana_audit_ship_completion_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-ship-completion-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-ship-completion-stale.mjs"));
    }

    #[test]
    fn branch_drift_dynatrace_event_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-dynatrace-event-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-dynatrace-event-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_vsync_arm_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM", "1");
        let (code, body) = handle("/v1/status/vulkan-present-vsync-arm", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM");
    }

    #[test]
    fn grafana_audit_replication_lag_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-replication-lag-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-replication-lag-stale.mjs"));
    }

    #[test]
    fn branch_drift_splunk_saved_search_tag_sync_http() {
        let (code, body) = handle(
            "/v1/status/branch-drift-splunk-saved-search-tag-sync",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-splunk-saved-search-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_swapchain_retire_handshake_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-swapchain-retire-handshake",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE");
    }

    #[test]
    fn grafana_audit_inventory_delivery_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-inventory-delivery-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-inventory-delivery-stale.mjs"));
    }

    #[test]
    fn branch_drift_datadog_monitor_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-datadog-monitor-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-datadog-monitor-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_drain_fence_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-drain-fence", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE");
    }

    #[test]
    fn grafana_audit_access_log_gap_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-access-log-gap-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-access-log-gap-stale.mjs"));
    }

    #[test]
    fn branch_drift_sumo_logic_event_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-sumo-logic-event-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-sumo-logic-event-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_flush_barrier_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-flush-barrier", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER");
    }

    #[test]
    fn grafana_audit_access_log_ship_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-access-log-ship-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-access-log-ship-stale.mjs"));
    }

    #[test]
    fn branch_drift_victorops_timeline_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-victorops-timeline-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-victorops-timeline-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_idle_signal_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-idle-signal", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL");
    }

    #[test]
    fn grafana_audit_event_notify_stale_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-event-notify-stale-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-event-notify-stale.mjs"));
    }

    #[test]
    fn branch_drift_xmatters_note_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-xmatters-note-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-xmatters-note-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_completion_fence_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-completion-fence", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE");
    }

    #[test]
    fn grafana_audit_replicate_notify_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-replicate-notify-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-replicate-notify-stale.mjs"));
    }

    #[test]
    fn branch_drift_servicenow_catalog_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-servicenow-catalog-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-servicenow-catalog-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_teardown_signal_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-teardown-signal", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL");
    }

    #[test]
    fn vulkan_present_queue_reset_barrier_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-reset-barrier", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER");
    }

    #[test]
    fn vulkan_present_queue_reinit_handshake_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-reinit-handshake", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE");
    }

    #[test]
    fn vulkan_present_queue_warm_resume_signal_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-warm-resume-signal", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL");
    }

    #[test]
    fn vulkan_present_queue_device_relink_fence_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-device-relink-fence", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE");
    }

    #[test]
    fn vulkan_present_queue_submit_relink_handshake_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-submit-relink-handshake",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE");
    }

    #[test]
    fn vulkan_present_queue_present_resubmit_gate_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-present-resubmit-gate",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE");
    }

    #[test]
    fn vulkan_present_queue_vsync_rearm_latch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-vsync-rearm-latch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH");
    }

    #[test]
    fn vulkan_present_queue_swapchain_tick_align_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-swapchain-tick-align",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN");
    }

    #[test]
    fn vulkan_present_queue_frame_pacing_latch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-frame-pacing-latch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH");
    }

    #[test]
    fn vulkan_present_queue_display_phase_lock_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-display-phase-lock", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK");
    }

    #[test]
    fn vulkan_present_queue_refresh_cadence_gate_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-refresh-cadence-gate",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE");
    }

    #[test]
    fn vulkan_present_queue_compositor_yield_gate_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-compositor-yield-gate",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE");
    }

    #[test]
    fn vulkan_present_queue_submit_throttle_gate_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-submit-throttle-gate",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE");
    }

    #[test]
    fn vulkan_present_queue_retire_defer_gate_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-retire-defer-gate", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE");
    }

    #[test]
    fn vulkan_present_queue_swapchain_recycle_defer_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-swapchain-recycle-defer",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER");
    }

    #[test]
    fn vulkan_present_queue_present_idle_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-present-idle-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_flush_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-flush-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_drain_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-drain-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_warmup_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-warmup-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_barrier_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-barrier-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_completion_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-completion-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_signal_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-signal-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH");
    }

    #[test]
    fn branch_drift_jira_component_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-jira-component-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-jira-component-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_teardown_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-teardown-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH");
    }

    #[test]
    fn branch_drift_gitlab_mr_label_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-gitlab-mr-label-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-gitlab-mr-label-tag-sync.mjs"));
    }

    #[test]
    fn vulkan_present_queue_reset_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-reset-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_reinit_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-reinit-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_device_relink_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-device-relink-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_warm_resume_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH", "1");
        let (code, body) = handle("/v1/status/vulkan-present-queue-warm-resume-stretch", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_submit_relink_stretch_http() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH", "1");
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-submit-relink-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_present_resubmit_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-present-resubmit-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_compositor_yield_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-compositor-yield-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_refresh_cadence_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-refresh-cadence-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_submit_throttle_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-submit-throttle-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_display_phase_lock_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-display-phase-lock-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_frame_pacing_latch_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-frame-pacing-latch-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_swapchain_tick_align_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-swapchain-tick-align-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_vsync_rearm_latch_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-vsync-rearm-latch-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH");
    }

    #[test]
    fn vulkan_present_queue_present_resubmit_gate_stretch_http() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH",
            "1",
        );
        let (code, body) = handle(
            "/v1/status/vulkan-present-queue-present-resubmit-gate-stretch",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains(r#""enabled":true"#));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH");
    }

    #[test]
    fn branch_drift_dynatrace_deployment_marker_tag_sync_http() {
        let (code, body) = handle(
            "/v1/status/branch-drift-dynatrace-deployment-marker-tag-sync",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("branch-drift-dynatrace-deployment-marker-tag-sync"));
    }

    #[test]
    fn grafana_audit_presign_get_stale_notify_http() {
        let (code, body) = handle("/v1/status/grafana-audit-presign-get-stale-notify", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-presign-get-stale.mjs"));
    }

    #[test]
    fn grafana_audit_restore_point_expiry_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-restore-point-expiry-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-restore-point-expiry-stale.mjs"));
    }

    #[test]
    fn grafana_audit_glacier_archive_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-glacier-archive-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-glacier-archive-stale.mjs"));
    }

    #[test]
    fn grafana_audit_glacier_restore_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-glacier-restore-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-glacier-restore-stale.mjs"));
    }

    #[test]
    fn branch_drift_pagerduty_schedule_tag_sync_http() {
        let (code, body) = handle("/v1/status/branch-drift-pagerduty-schedule-tag-sync", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-pagerduty-schedule-tag-sync.mjs"));
    }

    #[test]
    fn grafana_audit_multipart_upload_stale_notify_http() {
        let (code, body) = handle(
            "/v1/status/grafana-audit-multipart-upload-stale-notify",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("notify-grafana-audit-multipart-upload-stale.mjs"));
    }

    #[test]
    fn branch_drift_opsgenie_escalation_tag_sync_http() {
        let (code, body) = handle(
            "/v1/status/branch-drift-opsgenie-escalation-tag-sync",
            "GET",
        );
        assert_eq!(code, 200);
        assert!(body.contains("bridge-branch-drift-opsgenie-escalation-tag-sync.mjs"));
    }

    #[test]
    fn grafana_contact_provision_http() {
        std::env::set_var("LERTIVAINT_GRAFANA_CONTACT_API", "1");
        let (code, body) = handle("/v1/status/grafana-contact-provision", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("contact-points"));
        std::env::remove_var("LERTIVAINT_GRAFANA_CONTACT_API");
    }

    #[test]
    fn grafana_alert_channels_http() {
        std::env::set_var("LERTIVAINT_GRAFANA_ALERT_CHANNELS", "1");
        std::env::set_var(
            "LERTIVAINT_GRAFANA_ALERT_CHANNEL",
            "slack-explorer,email-oncall",
        );
        let (code, body) = handle("/v1/status/grafana-alerts", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("slack-explorer"));
        std::env::remove_var("LERTIVAINT_GRAFANA_ALERT_CHANNELS");
        std::env::remove_var("LERTIVAINT_GRAFANA_ALERT_CHANNEL");
    }

    #[test]
    fn deploy_profile_status_http() {
        std::env::set_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE", "store-sigv4");
        let (code, body) = handle("/v1/status/deploy-profile", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""profile":"store-sigv4""#));
        assert!(body.contains(r#""source":"deploy""#));
        std::env::remove_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE");
    }

    #[test]
    fn grafana_cloud_status_http() {
        std::env::set_var("LERTIVAINT_GRAFANA_CLOUD_EXPORT", "1");
        std::env::set_var("LERTIVAINT_GRAFANA_CLOUD_STACK", "demo-stack");
        let (code, body) = handle("/v1/status/grafana-cloud", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("osr-e2e-dashboard.json"));
        std::env::remove_var("LERTIVAINT_GRAFANA_CLOUD_EXPORT");
        std::env::remove_var("LERTIVAINT_GRAFANA_CLOUD_STACK");
    }

    #[test]
    fn renderer_profile_status_http() {
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "osr-e2e");
        let (code, body) = handle("/v1/status/renderer-profile", "GET");
        assert_eq!(code, 200);
        assert!(body.contains(r#""profile":"osr-e2e""#));
        assert!(body.contains(r#""catalog_match":true"#));
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }

    #[test]
    fn osr_e2e_prometheus_route_when_enabled() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_OSR_E2E_METRICS", "1");
        let (code, body) = handle("/v1/metrics/prometheus", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("lertivaint_osr_e2e_sigv4_presign_total"));
        std::env::remove_var("LERTIVAINT_OSR_E2E_METRICS");
    }

    #[test]
    fn page_doc_route() {
        let (code, body) = handle("/v1/doc?doc=42", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("doc 42") || body.contains("\"doc_id\":\"42\""));
    }

    #[test]
    fn arc_graph_product() {
        let (code, body) = handle("/v1/graph?route=graph", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("lertiva-arc"));
    }

    #[test]
    fn rejects_bad_archive_param() {
        let (code, _) = handle("/v1/preview?archive=..%2Fetc", "GET");
        assert_eq!(code, 400);
    }

    #[test]
    fn graph_paging_query_propagates() {
        let (code, body) = handle("/v1/graph?route=graph&offset=0&limit=2", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("\"paging\""));
    }
}
