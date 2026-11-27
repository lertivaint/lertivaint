//! ADR-470 F3 — arama dispatch günlük özet export / prune.

use lertiva_shell::{
    export_metrics_csv, list_metric_day_files, load_day_metrics, prune_metrics_older_than,
    utc_day_string_now, METRICS_RETENTION_DAYS,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        eprintln!("usage: lertiva-search-metrics export [--csv] [--day YYYY-MM-DD]");
        eprintln!("       lertiva-search-metrics prune [--days N]");
        std::process::exit(2);
    };
    match cmd {
        "export" => export_cmd(&args[2..]),
        "prune" => prune_cmd(&args[2..]),
        _ => {
            eprintln!("unknown command: {cmd}");
            std::process::exit(2);
        }
    }
}

fn export_cmd(rest: &[String]) {
    let mut csv = true;
    let mut days: Vec<String> = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--csv" => {
                csv = true;
                i += 1;
            }
            "--json" => {
                csv = false;
                i += 1;
            }
            "--day" => {
                if let Some(d) = rest.get(i + 1) {
                    days.push(d.clone());
                    i += 2;
                } else {
                    eprintln!("--day requires YYYY-MM-DD");
                    std::process::exit(2);
                }
            }
            other => {
                eprintln!("unknown flag: {other}");
                std::process::exit(2);
            }
        }
    }
    if days.is_empty() {
        days.push(utc_day_string_now());
    }
    if csv {
        match export_metrics_csv(&days) {
            Ok(body) => print!("{body}\n"),
            Err(e) => {
                eprintln!("export failed: {e}");
                std::process::exit(1);
            }
        }
    } else {
        match load_day_metrics(&days[0]) {
            Ok(file) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&file).unwrap_or_else(|e| e.to_string())
                );
            }
            Err(e) => {
                eprintln!("export failed: {e}");
                std::process::exit(1);
            }
        }
    }
}

fn prune_cmd(rest: &[String]) {
    let mut retention = METRICS_RETENTION_DAYS;
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == "--days" {
            if let Some(n) = rest.get(i + 1).and_then(|s| s.parse::<u64>().ok()) {
                retention = n;
                i += 2;
            } else {
                eprintln!("--days requires a number");
                std::process::exit(2);
            }
        } else {
            i += 1;
        }
    }
    match prune_metrics_older_than(retention) {
        Ok(n) => println!("pruned {n} file(s)"),
        Err(e) => {
            eprintln!("prune failed: {e}");
            std::process::exit(1);
        }
    }
    let _ = list_metric_day_files();
}
