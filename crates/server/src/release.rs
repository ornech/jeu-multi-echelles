//! The Linux release of the client, built on demand from the manager page: the Godot export, the
//! agent beside it, and the files of the repository the client reads, at the same places around
//! them; then one archive to hand to the players.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;

use serde_json::{Value, json};

/// The folder of the release, and its archive, under the build folder of the repository.
const NAME: &str = "sillage-linux";
/// The export preset of `client/export_presets.cfg`.
const PRESET: &str = "Linux";
/// The executable of the export and the agent beside it (`client/scripts/repository.gd`).
const EXECUTABLE: &str = "sillage.x86_64";
const AGENT: &str = "agent";
/// The template Godot exports with.
const TEMPLATE: &str = "linux_release.x86_64";
/// The files of the repository the client reads beside its project: the catalogue of the
/// surfaces (`client/data/pilote.json`) with the textures it names, and the vessel classes
/// (`client/deck/interior.gd`). The high-definition textures are not tracked: they go when present.
const BESIDE: [&str; 4] = [
    "tools/system_map/textures.json",
    "tools/system_map/textures",
    "data/catalogue/vaisseaux",
    "data/textures",
];

/// The build in progress, or the outcome of the last one.
#[derive(Default)]
pub struct Release {
    job: Option<JoinHandle<Result<PathBuf, String>>>,
    outcome: Option<Result<PathBuf, String>>,
    /// Where the steps of the last build are written.
    log: PathBuf,
}

impl Release {
    /// Starts a build in the background; its steps are written to `log`.
    pub fn start(&mut self, data: &Path, log: PathBuf) -> Result<Value, String> {
        if self.building() {
            return Err("release.pending".to_owned());
        }
        // Godot reads the paths it is given from the folder of the project.
        let data = fs::canonicalize(data).map_err(|_| "manager.io")?;
        self.outcome = None;
        self.log.clone_from(&log);
        self.job = Some(std::thread::spawn(move || build(&data, &log)));
        Ok(json!({}))
    }

    fn building(&mut self) -> bool {
        if self.job.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(job) = self.job.take()
        {
            self.outcome = Some(
                job.join()
                    .unwrap_or_else(|_| Err("release.interrupted".to_owned())),
            );
        }
        self.job.is_some()
    }

    /// What the page shows of it.
    pub fn state(&mut self) -> Value {
        if self.building() {
            return json!({ "status": "building" });
        }
        match &self.outcome {
            None => json!({ "status": "none" }),
            Some(Ok(archive)) => json!({ "status": "ready", "archive": archive }),
            Some(Err(reason)) => json!({ "status": "failed", "reason": reason, "log": self.log }),
        }
    }
}

fn build(data: &Path, log: &Path) -> Result<PathBuf, String> {
    let log = File::create(log).map_err(|_| "manager.io")?;
    let version = Command::new("godot")
        .arg("--version")
        .output()
        .map_err(|_| "release.godot_missing")?;
    let version = template_version(&String::from_utf8_lossy(&version.stdout))
        .ok_or("release.godot_missing")?;
    if !templates().join(&version).join(TEMPLATE).is_file() {
        return Err(format!("release.templates_missing {version}"));
    }
    let manifest = data.join("Cargo.toml");
    run(
        Command::new("cargo")
            .args(["build", "--release", "-p", "client", "--manifest-path"])
            .arg(&manifest),
        &log,
    )
    .map_err(|()| "release.agent_failed")?;
    let target = data.join("target");
    let folder = target.join(NAME);
    if folder.exists() {
        fs::remove_dir_all(&folder).map_err(|_| "manager.io")?;
    }
    let client = folder.join("client");
    fs::create_dir_all(&client).map_err(|_| "manager.io")?;
    let executable = client.join(EXECUTABLE);
    run(
        Command::new("godot")
            .arg("--headless")
            .arg("--path")
            .arg(data.join("client"))
            .arg("--export-release")
            .arg(PRESET)
            .arg(&executable),
        &log,
    )
    .map_err(|()| "release.export_failed")?;
    if !executable.is_file() {
        return Err("release.export_failed".to_owned());
    }
    fs::copy(target.join("release/client"), client.join(AGENT)).map_err(|_| "manager.io")?;
    for path in BESIDE {
        let from = data.join(path);
        if from.exists() {
            copy(&from, &folder.join(path)).map_err(|_| "manager.io")?;
        }
    }
    let archive = target.join(format!("{NAME}.tar.gz"));
    run(
        Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(&target)
            .arg(NAME),
        &log,
    )
    .map_err(|()| "release.archive_failed")?;
    Ok(archive)
}

/// Runs one step, its output in the log.
fn run(command: &mut Command, log: &File) -> Result<(), ()> {
    let out = log.try_clone().map_err(|_| ())?;
    let errors = log.try_clone().map_err(|_| ())?;
    let status = command
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(errors)
        .status()
        .map_err(|_| ())?;
    if status.success() { Ok(()) } else { Err(()) }
}

/// The folder of the export templates of Godot on Linux.
fn templates() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_default()
        .join("godot/export_templates")
}

/// The version of the templates of a Godot, from what `godot --version` prints:
/// `4.7.2.stable.official.ed1daf0bf` gives `4.7.2.stable`.
fn template_version(printed: &str) -> Option<String> {
    let parts: Vec<&str> = printed.trim().split('.').collect();
    let status = parts.iter().position(|part| part.parse::<u32>().is_err())?;
    (status >= 2).then(|| parts[..=status].join("."))
}

/// Copies a file, or a folder with all it holds.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    fs::copy(from, to).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_templates_go_by_the_version_and_status_of_godot() {
        assert_eq!(
            template_version("4.7.2.stable.official.ed1daf0bf\n").as_deref(),
            Some("4.7.2.stable")
        );
        assert_eq!(
            template_version("4.8.beta1.official.abc").as_deref(),
            Some("4.8.beta1")
        );
        assert_eq!(template_version(""), None);
        assert_eq!(template_version("godot"), None);
    }

    #[test]
    fn the_release_holds_what_the_client_reads_beside_its_project() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let pilot: Value = serde_json::from_str(
            &fs::read_to_string(root.join("client/data/pilote.json")).unwrap(),
        )
        .unwrap();
        let catalogue = pilot["textures"].as_str().unwrap();
        assert!(BESIDE.contains(&catalogue));
        let surfaces: Value =
            serde_json::from_str(&fs::read_to_string(root.join(catalogue)).unwrap()).unwrap();
        let folder = Path::new(catalogue).parent().unwrap();
        let generic = folder.join(surfaces["generic"]["directory"].as_str().unwrap());
        let hd = folder.join(surfaces["directory"].as_str().unwrap());
        let interior = fs::read_to_string(root.join("client/deck/interior.gd")).unwrap();
        for wanted in [generic.to_str().unwrap(), &normal(&hd)] {
            assert!(
                BESIDE.iter().any(|path| wanted.starts_with(path)),
                "{wanted} is not in the release"
            );
        }
        let sheets = interior
            .lines()
            .find_map(|line| line.strip_prefix("const SHEETS := "))
            .unwrap()
            .trim_matches('"');
        assert!(BESIDE.contains(&sheets));
        for path in &BESIDE[..3] {
            assert!(root.join(path).exists(), "{path} is missing");
        }
    }

    /// A relative path with its `..` resolved.
    fn normal(path: &Path) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for part in path.to_str().unwrap().split('/') {
            match part {
                ".." => {
                    parts.pop();
                }
                "." | "" => {}
                part => parts.push(part),
            }
        }
        parts.join("/")
    }
}
