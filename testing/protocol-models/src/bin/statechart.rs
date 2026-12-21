//! Generates operator Mermaid statechart (`chart.mmd`) and verification report (`report.md`).

use protocol_models::verify;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const MODELS: [&str; 5] = [
    "combat_turn",
    "combat_lifecycle_v2",
    "dungeon_walkable_rooms",
    "paperdoll_craft_economy",
    "auth_revocation_and_hotreload",
];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let model_name = args.first().map_or("combat_turn", String::as_str);
    if model_name == "--list" {
        println!("{}", MODELS.join("\n"));
        return ExitCode::SUCCESS;
    }
    let out_dir = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .map_or_else(|| PathBuf::from("/tmp/gaming-statechart"), PathBuf::from);

    let Some(report) = verify(model_name) else {
        eprintln!(
            "Unknown model {model_name}. Choose from {}",
            MODELS.join(", ")
        );
        return ExitCode::FAILURE;
    };

    if let Err(err) = fs::create_dir_all(&out_dir) {
        eprintln!("failed to create {}: {err}", out_dir.display());
        return ExitCode::FAILURE;
    }

    print!("{}", report.summary);
    if let Err(err) = fs::write(out_dir.join("chart.mmd"), &report.chart) {
        eprintln!("write chart.mmd: {err}");
        return ExitCode::FAILURE;
    }
    if let Err(err) = fs::write(out_dir.join("report.md"), &report.summary) {
        eprintln!("write report.md: {err}");
        return ExitCode::FAILURE;
    }
    if !report.passed {
        return ExitCode::FAILURE;
    }
    println!(
        "statechart PASS -> {}/{{chart.mmd,report.md}}",
        out_dir.display()
    );
    ExitCode::SUCCESS
}
