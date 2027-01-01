use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

struct Program {
    directory: PathBuf,
    path: PathBuf,
}

impl Program {
    fn new(source: &str) -> Self {
        let directory = std::env::temp_dir().join(format!(
            "epholang-cli-{}-{}",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("example.epho");
        fs::write(&path, source).unwrap();
        Self { directory, path }
    }

    fn command(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_epholang"))
            .args(args)
            .arg(&self.path)
            .output()
            .unwrap()
    }

    fn read(&self) -> String {
        fs::read_to_string(&self.path).unwrap()
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

#[test]
fn formatting_and_execution_agree_for_nested_interpolation_and_lists() {
    let source = concat!(
        "import \"strings\" as strings\n",
        "str name := \"Hexer\"\n",
        "ls<int> items := list<int>{\n\t7\n}\n",
        r##"Output("Result: #{strings:Repeat("Hi #{name}", items[1] - 5)} \"!\"\n")"##,
    );
    let program = Program::new(source);
    let initial = program.command(&["run"]);
    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );
    assert_eq!(initial.stdout, b"Result: Hi HexerHi Hexer \"!\"\n");

    assert!(!program.command(&["format", "--check"]).status.success());
    assert_eq!(program.read(), source);
    assert!(program.command(&["format"]).status.success());
    let formatted = program.read();
    assert!(formatted.contains("\t7,\n"));
    assert_eq!(program.command(&["run"]).stdout, initial.stdout);
    assert!(program.command(&["format", "--check"]).status.success());
    assert!(program.command(&["format"]).status.success());
    assert_eq!(program.read(), formatted);
}

#[test]
fn invalid_syntax_gets_a_position_and_leaves_the_file_untouched() {
    let source = "if true:\r\n  Output(1)\r\n";
    let program = Program::new(source);
    for command in [&["format"][..], &["format", "--check"][..]] {
        let result = program.command(command);
        assert!(!result.status.success());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains("Indentation must use tabs"), "{error}");
        assert!(error.contains("example.epho:2:1"), "{error}");
        assert_eq!(program.read(), source);
    }
}

#[test]
fn discard_preserves_short_circuiting_and_propagates_runtime_errors() {
    let program = Program::new(concat!(
        "procedure Display(str text):\n\tOutput(text)\n",
        "function Count() -> int:\n\treturn int 7\n",
        "procedure Show():\n\t_ = Count() + Count()\n\tDisplay(\"done\")\n",
        "Show()\n_ = false && (1 / 0 == 0.0)\nOutput(Count() + Count())",
    ));
    for command in ["tokens", "parse", "check"] {
        assert!(program.command(&[command]).status.success(), "{command}");
    }
    let result = program.command(&["run"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"done14");

    let program = Program::new(
        "function F() -> int:\n\treturn int 1\nOutput(\"before\")\n_ = F() / 0\nOutput(\"after\")",
    );
    assert!(program.command(&["check"]).status.success());
    let result = program.command(&["run"]);
    assert!(!result.status.success());
    assert_eq!(result.stdout, b"before\n");
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .to_lowercase()
            .contains("zero")
    );

    let program = Program::new("Output(\"before\")\n42");
    assert!(!program.command(&["check"]).status.success());
    let result = program.command(&["run"]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("_ = expression"));
}

#[test]
fn procedures_can_read_input_and_discard_values_in_order() {
    let program = Program::new(
        "procedure Read():\n\t_ = Input(\"A\") == Input(\"B\")\n\tOutput(Input(\"C\"))\nRead()",
    );
    let input = program.directory.join("input.txt");
    fs::write(&input, "first\nsecond\nlast\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_epholang"))
        .arg("run")
        .arg(&program.path)
        .stdin(fs::File::open(input).unwrap())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"ABClast");
}

#[test]
fn impure_call_chain_fails_before_output() {
    let program = Program::new(
        "Output(\"before\")\nprocedure Log():\n\tOutput(1)\nfunction Leaf() -> int:\n\tLog()\n\treturn int 1\nfunction Outer() -> int:\n\treturn int Leaf()\nOutput(Outer())",
    );
    for command in ["check", "run"] {
        let result = program.command(&[command]);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&result.stderr)
                .contains("Pure function 'Leaf' cannot call procedure 'Log'")
        );
    }
}

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_epholang"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn global_help_and_version_use_stdout() {
    let help = cli(&["--help"]);
    let default = cli(&[]);
    for result in [&help, &default] {
        assert_eq!(result.status.code(), Some(0));
        assert!(result.stderr.is_empty());
    }
    assert_eq!(default.stdout, help.stdout);
    let text = String::from_utf8(help.stdout).unwrap();
    for command in [
        "run",
        "check",
        "tokens",
        "parse",
        "format",
        "format --check",
    ] {
        assert!(text.contains(&format!("  {command} <file.epho>")));
    }
    assert!(text.contains("--help") && text.contains("--version"));
    let version = cli(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert!(version.stderr.is_empty());
    assert_eq!(
        version.stdout,
        concat!("Epholang v", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
}

#[test]
fn invalid_invocations_fail_before_opening_a_file() {
    for args in [
        &["hello"][..],
        &["something", "missing.epho"],
        &["invalid-command", "a", "b"],
    ] {
        let result = cli(args);
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert_eq!(
            String::from_utf8(result.stderr).unwrap(),
            format!(
                "Unknown command '{}'.\nRun 'epholang --help' to see available commands.\n",
                args[0]
            )
        );
    }
    for cmd in [
        "run",
        "check",
        "tokens",
        "parse",
        "format",
        "--help",
        "--version",
    ] {
        let mut cases = vec![vec![cmd, "a", "b"]];
        if !cmd.starts_with("--") {
            cases.push(vec![cmd]);
        }
        if cmd == "format" {
            cases.push(vec![cmd, "--check"]);
        }
        for args in cases {
            let result = cli(&args);
            assert_eq!(result.status.code(), Some(1));
            assert!(result.stdout.is_empty());
            assert!(
                String::from_utf8(result.stderr)
                    .unwrap()
                    .starts_with(&format!("Usage: epholang {cmd}"))
            );
        }
    }
}

#[test]
fn datatable_initializers_run_once_in_source_order() {
    let program = Program::new(concat!(
        "datatable pair:\n\tstr first\n\tstr second\n",
        "pair p := pair(\n\tstr second=Input(\"B\")\n\tstr first=Input(\"A\")\n)\n",
        "Output(\" #{p:first} #{p:second}\")\n",
    ));
    for command in ["tokens", "parse", "check", "format"] {
        let result = program.command(&[command]);
        assert!(
            result.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert!(program.read().contains("\tstr second = Input"));
    assert!(program.command(&["format", "--check"]).status.success());
    let input = program.directory.join("input.txt");
    fs::write(&input, "one\ntwo\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_epholang"))
        .arg("run")
        .arg(&program.path)
        .stdin(fs::File::open(input).unwrap())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"BA two one");
}

#[test]
fn mixed_logical_operators_require_grouping_in_every_expression_context() {
    for source in [
        "_ = true && false || true",
        "_ = true || false && true",
        "_ = (true && false || true)",
        "_ = (true || (false && true) && false)",
        "_ = !(true && false || true)",
        "bool value := true || false && true",
        "bool value := true\nvalue = true && false || true",
        "if true && false\n\t|| true:\n\tOutput(1)",
        "loop true || false\n\t&& true:\n\tbreak",
        "function F() -> bool:\n\treturn bool true || false && true",
        "Output(true && false || true)",
        "_ = list<bool>{true || false && true}",
        "Output(\"#{true || false && true}\")",
        r##"Output("#{Length("#{true && false || true}")}")"##,
        "datatable flag:\n\tbool value\n_ = flag(\n\tbool value = true && false || true\n)",
    ] {
        let program = Program::new(source);
        for command in ["parse", "check", "run", "format"] {
            let result = program.command(&[command]);
            assert!(!result.status.success(), "{command}: {source}");
            assert!(
                String::from_utf8_lossy(&result.stderr)
                    .contains("Mixing '&&' and '||' requires explicit grouping"),
                "{command}: {source}\n{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert_eq!(program.read(), source);
        }
    }
}

#[test]
fn explicit_logical_groups_survive_formatting_and_short_circuit() {
    let program = Program::new(concat!(
        "function Either(bool a, bool b) -> bool:\n\treturn bool a || b\n",
        "function Both(bool a, bool b) -> bool:\n\treturn bool a && b\n",
        "Output(false && (true || 1 / 0 == 0.0));",
        "Output(true || (false && 1 / 0 == 0.0))\n",
        "Output((false || true) && (true || false))\n",
        "Output((true && false) || true)\n",
        "Output(Either(false && false, true || false))\n",
        "Output(\"#{false || (true && false)}\")\n",
        "Output(Both(true && true && true, false || false || true))\n",
        "Output(3 * 2 == 6 && 2 + 3 * 4 == 14)\n",
    ));
    assert!(program.command(&["format"]).status.success());
    assert!(program.command(&["format", "--check"]).status.success());
    let result = program.command(&["run"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"falsetruetruetruetruefalsetruetrue");
}

#[test]
fn grouped_operands_run_left_to_right_and_skip_unused_input() {
    let program = Program::new(concat!(
        "Output((Input(\"A\") == \"first\" && Input(\"B\") == \"second\")",
        " || Input(\"skipped\") == \"unexpected\")\n",
        "Output(Input(\"C\") == \"last\")",
    ));
    let input = program.directory.join("input.txt");
    fs::write(&input, "first\nsecond\nlast\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_epholang"))
        .arg("run")
        .arg(&program.path)
        .stdin(fs::File::open(input).unwrap())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"ABtrueCtrue");
}

#[test]
fn every_example_is_formatted_and_idempotent() {
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut checked = 0;
    for entry in fs::read_dir(examples).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "epho") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let file = Program::new(&source.replace('\n', "\r\n"));
        for command in [["format"].as_slice(), &["format", "--check"], &["format"]] {
            let result = file.command(command);
            assert!(
                result.status.success(),
                "{path:?}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert_eq!(file.read(), source, "{path:?}");
        }
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn gamma_diagnostics_precede_execution() {
    for (source, diagnostic) in [
        ("function Log() -|:\n\tOutput(1)\nLog()", "Expected '->'"),
        (
            "function F() -> str:\n\treturn str Input(\"?\")\n_ = F()",
            "Pure function",
        ),
        (
            "int n := 1\nprocedure P():\n\tOutput(n)\nP()",
            "through a parameter",
        ),
        (
            "datatable row:\n\tint n\n_ = row(\n\tint n = 1\n\tint n = 2\n)",
            "Repeated cell",
        ),
        ("_ = false || true && false", "explicit grouping"),
        (
            "function F() -> none:\n\treturn none null\nF()",
            "Unused expression value",
        ),
    ] {
        let file = Program::new(&format!("Output(\"before\")\n{source}"));
        for command in ["check", "run"] {
            let result = file.command(&[command]);
            assert_eq!(result.status.code(), Some(1), "{source}");
            assert!(result.stdout.is_empty());
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(
                error.contains(diagnostic) && error.contains("example.epho:"),
                "{error}"
            );
        }
    }
}

#[test]
fn formatting_a_datatable_copy_preserves_output_at_integer_boundaries() {
    let program = Program::new(concat!(
        "datatable row :\n\tls<int> values\n",
        "function Change(row item) -> row :\n\titem:values[1] = 0\n\treturn row item\n",
        "row a := row(\n\tls<int> values=list<int>{9223372036854775807}\n)\n",
        "row b := Change(a);Output(\"#{a:values[1]} #{b:values[1]}\")",
    ));
    for command in ["run", "format", "run"] {
        let result = program.command(&[command]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        if command == "run" {
            assert_eq!(result.stdout, b"9223372036854775807 0");
        }
    }
    assert!(program.read().contains("values = list"));
}
