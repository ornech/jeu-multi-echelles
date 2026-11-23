//! G1 bench binary: `g1_bench <out_dir> <profile.json>...` runs the levels in
//! order, writes one JSON report per level and a Markdown summary.
//! Run it with `--release`: a debug build measures nothing useful.

use std::fmt::Write as _;
use std::process::ExitCode;

use g1_bench::{CountingAllocator, Fault, Profile, report_with_version, run_scale, version};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((out_dir, files)) = args.split_first().filter(|(_, f)| !f.is_empty()) else {
        eprintln!("usage: g1_bench <out_dir> <profile.json>...");
        return ExitCode::from(2);
    };
    match execute(out_dir, files) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn execute(out_dir: &str, files: &[String]) -> Result<(), String> {
    let mut profiles = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        profiles.push(Profile::from_json(&text).map_err(|e| format!("{file}: {e:?}"))?);
    }
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{out_dir}: {e}"))?;
    let version = version();
    let levels = run_scale(&profiles, Fault::None).map_err(|e| format!("{e:?}"))?;
    let mut summary = String::from("# Rapport du banc G1\n\n");
    if version["reproducible"] != true {
        summary
            .push_str("**NON REPRODUCTIBLE** : commit inconnu ou dépôt modifié au lancement.\n\n");
    }
    for (profile, level) in profiles.iter().zip(&levels) {
        let rep = report_with_version(profile, level, &version);
        let path = format!("{out_dir}/{}.json", profile.name);
        let json = serde_json::to_string_pretty(&rep).map_err(|e| e.to_string())?;
        std::fs::write(&path, json).map_err(|e| format!("{path}: {e}"))?;
        let _ = writeln!(
            summary,
            "## {}\n\n- faits : {}\n- exclusions : {}\n- facteur limitant : {}\n- rapport de charge (ppm) : {}\n- arrêt : {}\n",
            profile.name,
            rep["facts"],
            rep["exclusions"],
            rep["limiting_factor"],
            rep["load"]["ratio_ppm"],
            rep["stopped"],
        );
    }
    let path = format!("{out_dir}/resume.md");
    std::fs::write(&path, summary).map_err(|e| format!("{path}: {e}"))
}
