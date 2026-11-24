"""Tests de tools/garde_stockage.sh : contrôle de dépôt du banc de stockage M12
(BS-I3, BS-I4, BS-I5 ; BS-T01 à BS-T04 de specs/noyau/banc-g1-stockage.md ; plan de code, §6)."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
GUARD = REPO / "tools" / "garde_stockage.sh"

MARK = "PROVISIONAL(g1-storage)"
SPEC = "specs/noyau/banc-g1-stockage.md"
PLAN = "specs/noyau/banc-g1-stockage-plan-de-code.md"
VERIFIER = "tools/verifier.sh"
CRATE_FILES = (
    "crates/g1_storage/Cargo.toml",
    "crates/g1_storage/src/lib.rs",
    "crates/g1_storage/tests/grid.rs",
)
PROFILE = "tests/g1-storage/stockage-p1.json"
MARKED = (SPEC, PLAN, *CRATE_FILES, PROFILE)
ACCEPTANCE = "crates/g1_storage/tests/acceptance.rs"
WITH_DB = "crates/g1_storage/tests/avec_base.rs"
DOCUMENTED_COMMAND = "cargo test --release -p g1_storage --test acceptance -- --tags '@wip'"
CLEAN_VERIFIER = "#!/usr/bin/env bash\n# runs the tests\nexport XDG_CONFIG_HOME=/nonexistent\ncargo test --workspace\n"

# Built by concatenation so that this file does not itself hold a connection string with a secret.
SECRET_URL = "postgres" + "://" + "postgres" + ":" + "hunter2" + "@" + "127.0.0.1:55432/g1_bench"


def git(root, *args):
    subprocess.run(
        ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *args],
        cwd=root,
        check=True,
        capture_output=True,
    )


def write(root, name, text):
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def marked(text="x\n"):
    return f"// {MARK}: test\n{text}"


class GuardTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="garde-stockage-"))
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        git(self.root, "init", "-q")
        write(self.root, SPEC, marked())
        write(self.root, PLAN, marked(DOCUMENTED_COMMAND + "\n"))
        write(self.root, VERIFIER, CLEAN_VERIFIER)
        write(self.root, "crates/kernel/src/lib.rs", "pub fn f() {}\n")
        write(self.root, "crates/toy-world/src/lib.rs", "pub fn f() {}\n")
        write(self.root, "crates/server/src/lib.rs", "pub fn f() {}\n")
        write(self.root, "crates/g1_bench/src/lib.rs", "pub fn f() {}\n")
        write(self.root, "schemas/toy/a.json", "{}\n")
        write(self.root, "regles/a.json", "{}\n")
        write(self.root, "docs/glossaire.md", "x\n")
        shutil.copy(GUARD, self.root / "tools" / "garde_stockage.sh")
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "base")

    def run_guard(self):
        return subprocess.run(
            ["bash", "tools/garde_stockage.sh"], cwd=self.root, capture_output=True, text=True
        )

    def assert_ok(self):
        result = self.run_guard()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def assert_fails(self, code, *names):
        result = self.run_guard()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn(code, result.stdout)
        for name in names:
            self.assertIn(name, result.stdout)

    def add_crate(self):
        for name in CRATE_FILES:
            write(self.root, name, marked())
        write(self.root, PROFILE, '{"_provisional": "' + MARK + '"}\n')

    # BS-T01 : la marque dans les 5 premières lignes de chaque fichier concerné.

    def test_repo_without_crate_or_profile_passes(self):  # BS-T01
        self.assert_ok()

    def test_marked_crate_and_profile_pass(self):  # BS-T01
        self.add_crate()
        self.assert_ok()

    def test_an_unmarked_file_fails_and_is_named(self):  # BS-T01
        self.add_crate()
        for name in MARKED:
            with self.subTest(name=name):
                original = (self.root / name).read_text(encoding="utf-8")
                write(self.root, name, "no mark here\n")
                self.assert_fails("BS-T01", name)
                write(self.root, name, original)

    def test_a_mark_after_the_fifth_line_fails(self):  # BS-T01
        self.add_crate()
        write(self.root, CRATE_FILES[1], "a\nb\nc\nd\ne\n" + MARK + "\n")
        self.assert_fails("BS-T01", CRATE_FILES[1])

    def test_a_mark_on_the_fifth_line_passes(self):  # BS-T01
        self.add_crate()
        write(self.root, CRATE_FILES[1], "a\nb\nc\nd\n" + MARK + "\n")
        self.assert_ok()

    def test_an_untracked_unmarked_crate_file_fails(self):  # BS-T01
        self.add_crate()
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "crate")
        write(self.root, "crates/g1_storage/src/nouveau.rs", "fn f() {}\n")
        self.assert_fails("BS-T01", "crates/g1_storage/src/nouveau.rs")

    def test_a_build_directory_is_not_checked(self):  # BS-T01
        self.add_crate()
        write(self.root, "crates/g1_storage/target/debug/x.d", "no mark\n")
        write(self.root, ".gitignore", "target/\n")
        self.assert_ok()

    def test_a_missing_spec_or_plan_fails(self):  # BS-T01
        for name in (SPEC, PLAN):
            with self.subTest(name=name):
                (self.root / name).unlink()
                self.assert_fails("BS-T01", name)
                git(self.root, "checkout", "-q", "--", name)

    # BS-T02 : aucune référence depuis le noyau, le monde jouet, le serveur, les schémas, regles/.

    def test_a_reference_from_a_forbidden_place_fails(self):  # BS-T02
        for place in (
            "crates/kernel/src/lib.rs",
            "crates/toy-world/src/lib.rs",
            "crates/server/src/lib.rs",
            "schemas/toy/a.json",
            "regles/a.json",
        ):
            for spelling in ("g1-storage", "g1_storage"):
                with self.subTest(place=place, spelling=spelling):
                    write(self.root, place, f"use {spelling};\n")
                    self.assert_fails("BS-T02", place)
                    git(self.root, "checkout", "-q", "--", place)

    def test_references_from_the_bench_docs_and_tools_are_accepted(self):  # BS-T02
        write(self.root, "crates/g1_bench/src/lib.rs", "// see g1-storage and g1_storage\n")
        write(self.root, "docs/glossaire.md", "g1_storage\n")
        write(self.root, "tools/autre.sh", "echo g1_storage\n")
        self.assert_ok()

    def test_a_reference_from_an_untracked_file_fails(self):  # BS-T02
        write(self.root, "crates/kernel/tests/nouveau.rs", "// g1_storage\n")
        self.assert_fails("BS-T02", "crates/kernel/tests/nouveau.rs")

    # BS-T03 : verifier.sh ne lance ni mesure, ni Docker, ni psql ; aucun test non ignoré ne lit XDG_CONFIG_HOME.

    def test_verifier_never_launches_docker_psql_or_the_measure(self):  # BS-T03
        for line in (
            "docker run --rm postgres:19.0-trixie",
            "  psql -h 127.0.0.1 g1_bench",
            "cargo run --release -p g1_storage -- --profile p.json",
            "cargo test -p g1_storage -- --ignored",
            "cargo test -p g1_storage -- --include-ignored",
        ):
            with self.subTest(line=line):
                write(self.root, VERIFIER, CLEAN_VERIFIER + line + "\n")
                self.assert_fails("BS-T03", VERIFIER)

    def test_verifier_comments_and_duration_ignored_tests_are_accepted(self):  # BS-T03
        write(
            self.root,
            VERIFIER,
            CLEAN_VERIFIER
            + "# never docker, never psql, never cargo run -p g1_storage\n"
            + "cargo test --release --test duration -- --include-ignored\n",
        )
        self.assert_ok()

    def test_verifier_must_hide_the_machine_configuration(self):  # BS-T03
        write(self.root, VERIFIER, "#!/usr/bin/env bash\ncargo test --workspace\n")
        self.assert_fails("BS-T03", "XDG_CONFIG_HOME")

    def test_a_non_ignored_test_reading_the_url_fails(self):  # BS-T03
        write(self.root, WITH_DB, marked('#[test]\nfn t() { std::env::var("XDG_CONFIG_HOME"); }\n'))
        self.assert_fails("BS-T03", WITH_DB)

    def test_an_ignored_test_reading_the_url_passes(self):  # BS-T03
        write(
            self.root,
            WITH_DB,
            marked('#[test]\n#[ignore]\nfn t() { std::env::var("XDG_CONFIG_HOME"); }\n'),
        )
        self.assert_ok()

    def test_a_second_test_not_ignored_in_the_same_file_fails(self):  # BS-T03
        write(
            self.root,
            WITH_DB,
            marked(
                '#[test]\n#[ignore]\nfn a() { std::env::var("XDG_CONFIG_HOME"); }\n'
                "#[test]\nfn b() {}\n"
            ),
        )
        self.assert_fails("BS-T03", WITH_DB)

    def test_a_unit_test_module_reading_the_url_fails(self):  # BS-T03
        write(
            self.root,
            "crates/g1_storage/src/db.rs",
            marked('fn url() { std::env::var("XDG_CONFIG_HOME"); }\n#[cfg(test)]\nmod t {\n'
                   '    #[test]\n    fn u() { std::env::var("XDG_CONFIG_HOME"); }\n}\n'),
        )
        self.assert_fails("BS-T03", "crates/g1_storage/src/db.rs")

    def test_production_code_reading_the_url_passes(self):  # BS-T03
        write(
            self.root,
            "crates/g1_storage/src/db.rs",
            marked('fn url() { std::env::var("XDG_CONFIG_HOME"); }\n#[cfg(test)]\nmod t {}\n'),
        )
        self.assert_ok()

    def test_the_acceptance_harness_may_read_the_url_but_holds_no_test_attribute(self):  # BS-T03
        write(self.root, ACCEPTANCE, marked('fn main() { std::env::var("XDG_CONFIG_HOME"); }\n'))
        self.assert_ok()
        write(self.root, ACCEPTANCE, marked('#[test]\n#[ignore]\nfn t() {}\nfn main() {}\n'))
        self.assert_fails("BS-T03", ACCEPTANCE)

    def test_the_documented_command_must_be_in_the_plan(self):  # BS-T03
        write(self.root, PLAN, marked("no command\n"))
        self.assert_fails("BS-T03", "§8")

    # BS-T04 : ni .env, ni chaîne de connexion avec identifiant et mot de passe.

    def test_an_env_file_fails(self):  # BS-T04
        for name in (".env", "crates/g1_storage/.env", ".env.local"):
            with self.subTest(name=name):
                write(self.root, name, "G1_PG_PASSWORD=x\n")
                self.assert_fails("BS-T04", name)
                (self.root / name).unlink()

    def test_a_connection_string_with_a_password_fails(self):  # BS-T04
        for scheme in ("postgres", "postgresql"):
            with self.subTest(scheme=scheme):
                write(self.root, "docs/note.md", SECRET_URL.replace("postgres", scheme, 1) + "\n")
                self.assert_fails("BS-T04", "docs/note.md")

    def test_a_connection_string_in_an_untracked_report_fails(self):  # BS-T04
        write(self.root, "docs/rapport-banc-g1-stockage-2026-12-01.json", f'{{"url": "{SECRET_URL}"}}\n')
        self.assert_fails("BS-T04", "docs/rapport-banc-g1-stockage-2026-12-01.json")

    def test_placeholders_and_passwordless_urls_are_accepted(self):  # BS-T04
        write(
            self.root,
            "docs/note.md",
            "postgres" + "://postgres:${G1_PG_PASSWORD}@127.0.0.1:55432/g1_bench\n"
            + "postgres" + "://127.0.0.1:55432/g1_bench\n"
            + "postgres" + "://utilisateur:<mot de passe>@hote/base\n",
        )
        self.assert_ok()

    def test_the_guard_does_not_flag_itself_on_the_real_repository(self):  # BS-T04
        result = subprocess.run(
            ["bash", str(GUARD)], cwd=REPO, capture_output=True, text=True
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
