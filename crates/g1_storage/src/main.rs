//! PROVISIONAL(g1-storage): command line of the storage bench (specs/noyau/banc-g1-stockage-plan-de-code.md
//! section 8) ; exit: accepted decision on the durable FactLog schema. The URL comes from the
//! environment and is never printed.
use g1_storage::profile::Profile;
use g1_storage::report::{to_json, to_markdown, to_text};
use g1_storage::runner::{Environment, run_observed};
use g1_storage::storage::{self, NOT_DECLARED, Reading, resolve};
use std::process::{Command, exit};

fn fail(message: &str) -> ! {
    eprintln!("g1_storage: {message}");
    exit(2);
}

fn command_output(program: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new(program).args(arguments).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Reads what it can of the storage under the Docker volume; whatever fails stays `None`.
fn read_storage(volume: &str) -> Reading {
    let mut reading = Reading::default();
    if let Some(info) = command_output(
        "docker",
        &[
            "info",
            "--format",
            "{{.OperatingSystem}}|{{.KernelVersion}}",
        ],
    ) {
        let (system, kernel) = info.trim().split_once('|').unwrap_or((info.trim(), ""));
        reading.docker_mode = Some(storage::docker_mode(system, kernel));
    }
    let mountpoint = command_output(
        "docker",
        &["volume", "inspect", "--format", "{{.Mountpoint}}", volume],
    );
    let df = mountpoint
        .as_deref()
        .map(str::trim)
        .and_then(|path| command_output("df", &["--output=source,fstype", path]));
    if let Some((device, filesystem)) = df.as_deref().and_then(storage::parse_df) {
        let name = device.rsplit('/').next().unwrap_or("");
        let rotational = std::fs::read_to_string(format!(
            "/sys/block/{}/queue/rotational",
            name.trim_end_matches(|c: char| c.is_ascii_digit())
        ))
        .ok();
        reading.disk_type = storage::disk_type(&device, rotational.as_deref());
        reading.filesystem = Some(filesystem);
    }
    reading
}

fn main() {
    let mut profile_path = None;
    let mut short_trial = None;
    let mut out = String::from("target/g1-storage-report");
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let value = arguments.next();
        match (argument.as_str(), value) {
            ("--profile", Some(v)) => profile_path = Some(v),
            ("--short-trial", Some(v)) => {
                short_trial = Some(
                    v.parse::<u64>()
                        .unwrap_or_else(|_| fail("--short-trial needs a number")),
                )
            }
            ("--out", Some(v)) => out = v,
            _ => fail("usage: --profile <file> [--short-trial <facts>] [--out <prefix>]"),
        }
    }
    let path = profile_path.unwrap_or_else(|| fail("--profile is required"));
    let source =
        std::fs::read_to_string(&path).unwrap_or_else(|_| fail("the profile cannot be read"));
    let profile = Profile::from_json(&source).unwrap_or_else(|e| fail(&e.to_string()));
    let url = std::env::var("G1_PG_URL").unwrap_or_else(|_| fail("G1_PG_URL is not set"));
    let declared = |name: &str| std::env::var(name).unwrap_or_else(|_| NOT_DECLARED.to_string());
    let environment = Environment {
        image_label: declared("G1_PG_IMAGE"),
        image_digest: declared("G1_PG_IMAGE_DIGEST"),
        short_trial,
    };
    let total = std::time::Instant::now();
    let mut report = run_observed(&url, &profile, &environment, &mut |combination, elapsed| {
        if short_trial.is_some() {
            println!("{:>8} ms  {combination:?}", elapsed.as_millis());
        }
    })
    .unwrap_or_else(|e| fail(&e.to_string()));
    if short_trial.is_some() {
        println!("total : {} s", total.elapsed().as_secs());
    }
    report.storage = resolve(
        &profile.storage_declared,
        &read_storage(&profile.docker_volume),
    );
    let json = to_json(&report).unwrap_or_else(|e| fail(&e.to_string()));
    let mut markdown = to_markdown(&report).unwrap_or_else(|e| fail(&e.to_string()));
    if short_trial.is_some() {
        markdown = format!("> essai court, non retenu\n\n{markdown}");
    }
    std::fs::write(format!("{out}.json"), to_text(&json))
        .unwrap_or_else(|_| fail("cannot write the JSON report"));
    std::fs::write(format!("{out}.md"), markdown)
        .unwrap_or_else(|_| fail("cannot write the Markdown report"));
    println!("report written: {out}.json, {out}.md");
}
