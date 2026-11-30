//! Operatör AI terminali — chrome://fluidity içinde şablonlu ajan raporu.

use serde::Serialize;
use serde_json::Value;

pub const SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT: &str = "shell-operator-agent-terminal-v1";

pub const AGENT_REPORT_MARKERS: (&str, &str) =
    ("BEGIN_AGENT_FLUIDITY_REPORT", "END_AGENT_FLUIDITY_REPORT");

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellOperatorAgentReport {
    pub contract: String,
    pub template_id: String,
    pub generated_at_unix_ms: u128,
    pub body: String,
    pub cursor_channels: Vec<String>,
    pub verify_commands: Vec<String>,
    pub support_export_filenames: Vec<String>,
    pub parity_gap_count: usize,
    pub fluidity_felt_percent: u8,
    pub shell_fix_wave: String,
}

fn normalize_template(id: &str) -> &'static str {
    match id.trim().to_ascii_lowercase().as_str() {
        "markdown" | "md" => "markdown",
        "github" | "github_issue" | "issue" => "github_issue",
        "json" | "compact" => "json",
        _ => "cursor",
    }
}

fn val_str(v: &Value, path: &[&str]) -> String {
    let mut cur = v;
    for key in path {
        cur = match cur.get(*key) {
            Some(x) => x,
            None => return String::new(),
        };
    }
    match cur {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => cur.to_string(),
    }
}

fn val_u8(v: &Value, path: &[&str]) -> u8 {
    val_str(v, path).parse().unwrap_or(0)
}

fn top_parity_gaps(bundle: &Value, limit: usize) -> Vec<String> {
    bundle
        .get("parity_gaps")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .take(limit)
                .filter_map(|g| {
                    let program = g.get("program")?.as_str()?;
                    let tier = g.get("field_tier").and_then(|t| t.as_str()).unwrap_or("—");
                    let pct = g
                        .get("field_completeness_percent")
                        .and_then(|p| p.as_u64())
                        .unwrap_or(0);
                    Some(format!("{program} ({tier}, %{pct})"))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn verify_commands(bundle: &Value) -> Vec<String> {
    bundle
        .get("verify_commands")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn support_exports(bundle: &Value) -> Vec<String> {
    bundle
        .get("support_export_filenames")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn cursor_channels() -> Vec<String> {
    vec![
        "A: LERTIVAINT_CURSOR_AGENT_RELAY_URL (relay)".into(),
        "B: LERTIVAINT_GITHUB_PAT_FILE + issue (GitHub)".into(),
        "C: LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL (Slack/Linear)".into(),
        "D: LERTIVAINT_CURSOR_MCP_LOCAL_ENABLE + scripts/mcp-local-bridge.mjs".into(),
        "E: CURSOR_API_KEY / shell_launch_cursor_cloud_agent".into(),
    ]
}

fn fluidity_section(fluidity: &Value) -> Vec<String> {
    vec![
        format!(
            "felt_fluidity_estimate_percent: {}",
            val_u8(fluidity, &["felt_fluidity_estimate_percent"])
        ),
        format!(
            "intel_felt_tier: {}",
            val_str(fluidity, &["intel_felt_tier"])
        ),
        format!(
            "fused_hz_estimate: {}",
            val_str(fluidity, &["fused_hz_estimate"])
        ),
        format!(
            "live_frame_sample_count: {}",
            val_str(fluidity, &["live_frame_sample_count"])
        ),
        format!(
            "paint_tick_hz_estimate: {}",
            val_str(fluidity, &["paint_tick_hz_estimate"])
        ),
        format!(
            "scroll_jank_count_60s: {}",
            val_str(fluidity, &["scroll_jank_count_60s"])
        ),
        format!("contract: {}", val_str(fluidity, &["contract"])),
    ]
}

fn report_block(bundle: &Value, fluidity: &Value, devtools: &Value, wave: &str) -> String {
    let felt = val_u8(bundle, &["fluidity_felt_estimate_percent"]);
    let tier = val_str(bundle, &["fluidity_intel_felt_tier"]);
    let gaps = top_parity_gaps(bundle, 8);
    let devtools_pct = val_u8(devtools, &["field_completeness_percent"]);
    let cef_ready = val_str(bundle, &["runtime", "cef_runtime_ready"]);
    let mut lines = vec![
        AGENT_REPORT_MARKERS.0.to_string(),
        format!("contract: {SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT}"),
        format!("shell_fix_wave: {wave}"),
        format!("app_version: {}", val_str(bundle, &["app_version"])),
        "goal: <sorunu bir cümleyle yazın>".into(),
        String::new(),
        "## Fluidity".into(),
    ];
    lines.extend(fluidity_section(fluidity));
    lines.push(format!("bundle_felt_percent: {felt}"));
    lines.push(format!("bundle_intel_tier: {tier}"));
    lines.push(String::new());
    lines.push("## Runtime".into());
    lines.push(format!("cef_runtime_ready: {cef_ready}"));
    lines.push(format!(
        "tab_count: {}",
        val_str(bundle, &["runtime", "tab_count"])
    ));
    lines.push(format!(
        "osr_compositor_surface_live: {}",
        val_str(bundle, &["runtime", "osr_compositor_surface_live"])
    ));
    lines.push(format!(
        "last_renderer_nav_error: {}",
        val_str(bundle, &["engine", "last_renderer_nav_error"])
    ));
    lines.push(String::new());
    lines.push("## DevTools parity".into());
    lines.push(format!("field_completeness_percent: {devtools_pct}"));
    lines.push(format!(
        "contract: {}",
        val_str(devtools, &["devtools_cpf8_contract"])
    ));
    lines.push(String::new());
    lines.push("## Parity gaps (özet)".into());
    for g in gaps {
        lines.push(format!("- {g}"));
    }
    lines.push(String::new());
    lines.push("## Verify (önerilen)".into());
    for cmd in verify_commands(bundle).iter().take(6) {
        lines.push(format!("- `{cmd}`"));
    }
    lines.push(String::new());
    lines.push("## Support exports".into());
    for f in support_exports(bundle).iter().take(8) {
        lines.push(format!("- ~/Library/Application Support/lertivaint/{f}"));
    }
    lines.push(String::new());
    lines.push(AGENT_REPORT_MARKERS.1.to_string());
    lines.join("\n")
}

fn render_markdown(bundle: &Value, fluidity: &Value, devtools: &Value, wave: &str) -> String {
    let block = report_block(bundle, fluidity, devtools, wave);
    format!(
        "# Lertivaint Explorer — operatör raporu\n\n{block}\n\n---\n\n### Cursor kanalları\n\n{}",
        cursor_channels()
            .iter()
            .map(|c| format!("- {c}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn render_github_issue(bundle: &Value, fluidity: &Value, devtools: &Value, wave: &str) -> String {
    let felt = val_u8(bundle, &["fluidity_felt_estimate_percent"]);
    let tier = val_str(bundle, &["fluidity_intel_felt_tier"]);
    let fused = val_str(fluidity, &["fused_hz_estimate"]);
    format!(
        "title: [fluidity] felt %{felt} tier {tier} fused_hz {fused} (wave {wave})\n\n{}",
        report_block(bundle, fluidity, devtools, wave)
    )
}

pub fn build_operator_agent_report(
    template_id: &str,
    bundle: &Value,
    fluidity: &Value,
    devtools: &Value,
) -> Result<ShellOperatorAgentReport, String> {
    let template = normalize_template(template_id);
    let wave = val_str(bundle, &["shell_fix_wave"]);
    let felt = val_u8(bundle, &["fluidity_felt_estimate_percent"]);
    let gap_count = bundle
        .get("parity_gaps")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let body = match template {
        "markdown" => render_markdown(bundle, fluidity, devtools, &wave),
        "github_issue" => render_github_issue(bundle, fluidity, devtools, &wave),
        "json" => serde_json::to_string_pretty(&serde_json::json!({
            "contract": SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT,
            "template_id": template,
            "shell_fix_wave": wave,
            "fluidity": fluidity,
            "devtools_field_percent": val_u8(devtools, &["field_completeness_percent"]),
            "bundle_summary": {
                "felt_percent": felt,
                "tier": val_str(bundle, &["fluidity_intel_felt_tier"]),
                "parity_gap_count": gap_count,
            },
            "verify_commands": verify_commands(bundle),
            "support_export_filenames": support_exports(bundle),
        }))
        .map_err(|e| e.to_string())?,
        _ => {
            let mut body = report_block(bundle, fluidity, devtools, &wave);
            body.push_str("\n\n### Cursor Cloud Agent\n\n");
            body.push_str(&val_str(
                bundle,
                &["cursor_agent", "cursor_cloud_agents_note"],
            ));
            body.push_str("\n\n### Kanallar\n");
            for ch in cursor_channels() {
                body.push('\n');
                body.push_str(&ch);
            }
            body.push_str("\n\n### Bundle JSON (kısaltılmamış)\n```json\n");
            body.push_str(&serde_json::to_string_pretty(bundle).unwrap_or_else(|_| "{}".into()));
            body.push_str("\n```\n");
            body
        }
    };
    Ok(ShellOperatorAgentReport {
        contract: SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT.to_string(),
        template_id: template.to_string(),
        generated_at_unix_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
        body,
        cursor_channels: cursor_channels(),
        verify_commands: verify_commands(bundle),
        support_export_filenames: support_exports(bundle),
        parity_gap_count: gap_count,
        fluidity_felt_percent: felt,
        shell_fix_wave: wave,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_template_has_markers() {
        let bundle = serde_json::json!({
            "shell_fix_wave": "test-wave",
            "app_version": "0.0.43",
            "fluidity_felt_estimate_percent": 45,
            "fluidity_intel_felt_tier": "aspirational",
            "parity_gaps": [],
            "verify_commands": ["node scripts/verify-shell-fluidity-diag-surface.mjs"],
            "support_export_filenames": ["cpf3-fluidity-status-last.json"],
            "runtime": { "cef_runtime_ready": false, "tab_count": 1, "osr_compositor_surface_live": false },
            "engine": { "last_renderer_nav_error": null },
            "cursor_agent": { "cursor_cloud_agents_note": "attach bundle" }
        });
        let fluidity = serde_json::json!({
            "felt_fluidity_estimate_percent": 45,
            "intel_felt_tier": "aspirational",
            "fused_hz_estimate": 0.0,
            "contract": "cpf3"
        });
        let devtools = serde_json::json!({ "field_completeness_percent": 85, "devtools_cpf8_contract": "cpf8" });
        let report = build_operator_agent_report("cursor", &bundle, &fluidity, &devtools).unwrap();
        assert!(report.body.contains(AGENT_REPORT_MARKERS.0));
        assert!(report.body.contains(AGENT_REPORT_MARKERS.1));
        assert_eq!(report.contract, SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT);
    }
}
