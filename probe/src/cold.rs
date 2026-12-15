//! What a process pays the first time it asks the system for a symbol, what
//! asking for every role's symbol costs before anything is drawn, and what
//! the first drawing costs after that.
//!
//! A first time exists once in a process, so each figure comes from a process
//! of its own, and the figures of several processes are put side by side.

use crate::symbols::{roles, spread};
use crate::system_symbols;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

fn milliseconds(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1e3
}

fn microseconds(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1e6
}

/// One process. `variant` is `app` when the application object is made first,
/// as the app's window backend does before any icon is asked for, and `bare`
/// when the first thing the process asks AppKit for is a symbol.
pub fn once(table: &Path, variant: &str) -> u32 {
    let roles = roles(table);
    let mut application = 0.0;
    if variant == "app" {
        let started = Instant::now();
        let _application = objc2_app_kit::NSApplication::sharedApplication(
            objc2::MainThreadMarker::new().expect("the probe runs on the main thread"),
        );
        application = milliseconds(started);
    }

    // Nothing has asked AppKit for an image before this line.
    let started = Instant::now();
    let first_found = system_symbols::exists(&roles[0].name);
    let first_lookup = milliseconds(started);

    let mut found = vec![first_found];
    let mut lookups = Vec::new();
    let started_all = Instant::now();
    for role in &roles[1..] {
        let started = Instant::now();
        let has = system_symbols::exists(&role.name);
        lookups.push(microseconds(started));
        found.push(has);
    }
    let lookups_total = milliseconds(started_all);
    let (lookup_median, lookup_least, lookup_most) = spread(&lookups);

    // Roles share symbols; each symbol is drawn once, in the table's order.
    let mut names: Vec<&str> = Vec::new();
    for (role, has) in roles.iter().zip(&found) {
        if *has && !names.contains(&role.name.as_str()) {
            names.push(&role.name);
        }
    }
    let missing = found.iter().filter(|has| !**has).count();

    let (mut first_draw, mut draws_total) = (0.0, 0.0);
    let mut draws = Vec::new();
    let mut not_drawn = 0u32;
    if let Some((first, rest)) = names.split_first() {
        let started = Instant::now();
        let drawn = system_symbols::draw(first, 32, 32);
        first_draw = milliseconds(started);
        not_drawn += u32::from(drawn.is_none());
        let started_all = Instant::now();
        for name in rest {
            let started = Instant::now();
            let drawn = system_symbols::draw(name, 32, 32);
            draws.push(microseconds(started));
            not_drawn += u32::from(drawn.is_none());
        }
        draws_total = milliseconds(started_all);
    }
    let (draw_median, draw_least, draw_most) = spread(&draws);

    println!(
        "cold\tvariant={variant}\tapplication_ms={application:.3}\tfirst_lookup_ms={first_lookup:.3}\tfirst_found={}\tother_lookups={}\tother_lookups_total_ms={lookups_total:.3}\tother_lookup_median_us={lookup_median:.2}\tother_lookup_least_us={lookup_least:.2}\tother_lookup_most_us={lookup_most:.2}\troles_without_symbol={missing}\tsymbols={}\tfirst_draw_ms={first_draw:.3}\tother_draws={}\tother_draws_total_ms={draws_total:.3}\tother_draw_median_us={draw_median:.1}\tother_draw_least_us={draw_least:.1}\tother_draw_most_us={draw_most:.1}\tnot_drawn={not_drawn}",
        u8::from(first_found),
        lookups.len(),
        names.len(),
        draws.len(),
    );
    0
}

/// What is shown of a process's figures: the key in its line, what it is, and its unit.
const SHOWN: [(&str, &str, &str); 9] = [
    ("application_ms", "making the application object", "ms"),
    ("first_lookup_ms", "the first lookup of a symbol", "ms"),
    ("other_lookups_total_ms", "all the other lookups together", "ms"),
    ("other_lookup_median_us", "one of the other lookups, the median", "us"),
    ("other_lookup_most_us", "one of the other lookups, the slowest", "us"),
    ("first_draw_ms", "the first drawing, 32x32 pixels, after every lookup", "ms"),
    ("other_draws_total_ms", "all the other drawings together", "ms"),
    ("other_draw_median_us", "one of the other drawings, the median", "us"),
    ("other_draw_most_us", "one of the other drawings, the slowest", "us"),
];

/// Starts `times` processes of each variant, one after another, and puts
/// their figures side by side. The very first process is the first on this
/// machine to ask for a symbol on the probe's behalf, so it is shown apart.
pub fn runs(table: &Path, upload: &Path, times: u32) -> u32 {
    std::fs::create_dir_all(upload).expect("the upload folder is made");
    let program = std::env::current_exe().expect("the probe knows its own path");
    let mut failures = 0;
    let mut rows: Vec<(&str, u32, BTreeMap<String, f64>)> = Vec::new();
    let mut lines = String::new();
    for run in 1..=times {
        for variant in ["app", "bare"] {
            let output = std::process::Command::new(&program)
                .arg("cold-once")
                .arg(table)
                .arg(variant)
                .output()
                .expect("a process of the probe starts");
            let text = String::from_utf8_lossy(&output.stdout);
            let Some(line) = text.lines().find(|line| line.starts_with("cold\t")) else {
                failures += 1;
                println!(
                    "FAIL  process {run} ({variant}) gave no figures: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
                continue;
            };
            let _ = writeln!(lines, "process={run}\t{}", line.trim_start_matches("cold\t"));
            let mut values = BTreeMap::new();
            for field in line.split('\t') {
                if let Some((key, value)) = field.split_once('=') {
                    if let Ok(value) = value.parse::<f64>() {
                        values.insert(key.to_owned(), value);
                    }
                }
            }
            rows.push((variant, run, values));
        }
    }
    std::fs::write(upload.join("cold.tsv"), &lines).expect("the figures are written");

    for (variant, what) in [
        ("app", "with the application object made first, as in the app"),
        ("bare", "with a symbol as the first thing asked of AppKit"),
    ] {
        let of: Vec<&BTreeMap<String, f64>> = rows
            .iter()
            .filter(|(of, _, _)| *of == variant)
            .map(|(_, _, values)| values)
            .collect();
        println!("== a fresh process, {what} ({} processes) ==", of.len());
        let Some(first) = of.first() else { continue };
        let count = |key: &str| first.get(key).copied().unwrap_or_default();
        println!(
            "      each process: 1 first lookup, {} other lookups ({} roles without a symbol), then {} symbols drawn once each ({} not drawn)",
            count("other_lookups"),
            count("roles_without_symbol"),
            count("symbols"),
            count("not_drawn"),
        );
        for (key, shown, unit) in SHOWN {
            let values: Vec<f64> = of.iter().filter_map(|values| values.get(key).copied()).collect();
            if values.len() < 2 {
                continue;
            }
            let (median, least, most) = spread(&values[1..]);
            println!(
                "{shown}: process 1: {:.3} {unit}; processes 2 to {}: median {median:.3} {unit}, {least:.3} to {most:.3} {unit} (n = {})",
                values[0],
                values.len(),
                values.len() - 1,
            );
        }
    }
    println!();
    println!("cold: {failures} failures");
    failures
}
