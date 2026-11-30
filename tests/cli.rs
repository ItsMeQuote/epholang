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
fn discard_evaluates_once_preserves_order_and_propagates_runtime_errors() {
    let program = Program::new(concat!(
        "function Display(str text) -|:\n\tOutput(text)\n",
        "function Count() -> int:\n\tDisplay(\"C\")\n\treturn int 7\n",
        "function Find() -> none:\n\tDisplay(\"F\")\n\treturn none null\n",
        "function Once() -> bool:\n\tDisplay(\"?\")\n\treturn bool true\n",
        "_ = Count() + Count()\n_ = false && Once()\n",
        "int x := Count()\nx = Count() + x\nOutput(x)\n",
        "_ = Find()\nnone found := Find()\nOutput(found)\nDisplay(\"!\")\n",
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
    assert_eq!(result.stdout, b"CCCC14FFnull!");

    let program = Program::new(
        "function F() -> int:\n\tOutput(\"before\")\n\treturn int 1\n_ = F() / 0\nOutput(\"after\")",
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
