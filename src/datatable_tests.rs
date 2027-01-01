use super::*;

const SCHEMA: &str = "datatable sample:\n\tint count\n\tls<int> items\n";
const INSTANCE: &str =
    "sample a := sample(\n\tls<int> items = list<int>{4}\n\tint count = 2 + 1\n)\n";

fn rejected(source: &str, message: &str) {
    let diagnostics = match check_source(source) {
        Err(Failure::Static(errors)) => errors,
        Err(Failure::Syntax(error)) => vec![error],
        _ => panic!("Expected rejection: {source}"),
    };
    assert!(
        diagnostics.iter().any(|e| e.message.contains(message)),
        "{source}: {diagnostics:?}"
    );
}

#[test]
fn values_are_nominal_and_deeply_copied() {
    let program = format!(
        "{SCHEMA}function Change(sample x) -> sample:\n\tx:items[1] = 9\n\treturn sample x\nprocedure Clear(sample x):\n\tx:items = list<int>{{0}}\n{INSTANCE}sample b := a\nb:count = 0\nb = Change(a)\nClear(a)\nsample c := a\nc:items[1] = 9\n_ = b == c && a != b && a:count == 3 && a:items[1] == 4"
    );
    assert_eq!(evaluate_checked(&program).unwrap(), Value::Bool(true));
}

#[test]
fn modules_and_interpolation_resolve_distinct_colon_uses() {
    let program = format!(
        "import \"types\" as t\nimport \"math\" as m\n{SCHEMA}{INSTANCE}_ = \"#{{t:DeclaredTypeOf(a)}}/#{{t:CurrentTypeOf(a)}}/#{{m:Maximum(a:count, a:items[1])}}\""
    );
    assert_eq!(
        evaluate_checked(&program).unwrap(),
        Value::Str("sample/sample/4".into())
    );
}

#[test]
fn schemas_obey_declaration_order_names_and_layout() {
    for (source, diagnostic) in [
        ("datatable p:", "indented block"),
        ("if true:\n\tdatatable p:\n\t\tint x", "top level"),
        ("datatable p:\n\tint x\n\tflt x", "Duplicate Datatable cell"),
        ("datatable p:\n\tint x = 1", "newline after cell"),
        ("datatable p:\n\tOutput(1)", "cell type"),
        (
            "datatable p:\n\tprocedure Run():\n\t\tOutput(1)",
            "cell type",
        ),
        ("datatable p:\n\tp x", "nested Datatable"),
        ("datatable p:\n\tq x\ndatatable q:\n\tp x", "cell type"),
        (
            "datatable p:\n\tint x\ndatatable p:\n\tint y",
            "Duplicate Datatable",
        ),
        ("datatable p:\n\tint x", "Unused Datatable"),
        ("p a := 1\ndatatable p:\n\tint x", "variable type"),
        ("int p := 0\ndatatable p:\n\tint x", "already declared"),
        (
            "datatable p:\n\tint x\nprocedure p():\n\tOutput(1)",
            "already declared",
        ),
        (
            "datatable p:\n\tint x\nls<p> a := list<int>{1}",
            "list element type",
        ),
        ("datatable p:\n\tint x\np | none a := null", "union types"),
    ] {
        rejected(source, diagnostic);
    }
}

#[test]
fn constructor_requires_one_typed_initializer_per_cell() {
    for (body, diagnostic) in [
        ("int count = 1", "Missing cell"),
        ("flt count = 1.0", "requires annotation"),
        ("int count = 1.0", "expects int"),
        ("int unknown = 1", "Unknown cell"),
        ("int count = 1\n\tint count = 2", "Repeated cell"),
        ("1", "identifier"),
    ] {
        rejected(&format!("{SCHEMA}_ = sample(\n\t{body}\n)"), diagnostic);
    }
    for init in [
        "sample()",
        "sample(1, 2)",
        "sample(int count = 1)",
        "sample(\nint count = 1\n)",
        "sample(\n\tint count = 1)",
        "sample(\n\tint count = 1,\n)",
    ] {
        assert!(
            parse_source(&format!("{SCHEMA}_ = {init}")).is_err(),
            "{init}"
        );
    }
}

#[test]
fn unsupported_uses_are_rejected_before_execution() {
    for (bad, message) in [
        ("a:z = 1", "Unknown cell"),
        ("_ = a:z", "Unknown cell"),
        ("a:count = 2.5", "expects int"),
        ("a:count[1] = 1", "list cell"),
        ("int n := 1\n_ = n:x", "not a Datatable"),
        ("_ = a + a", "cannot be applied"),
        ("Output(a)", "entire Datatable"),
        ("Output(\"#{a}\")", "entire Datatable"),
        ("_ = t:Convert(a, str)", "cannot convert"),
        ("_ = a.count", "character"),
        ("_ = a == b", "cannot be applied"),
        ("a = b", "Cannot assign"),
        (
            "function F(sample p) -> other:\n\treturn other p\n_ = F(a)",
            "return",
        ),
        (
            "procedure P(sample p):\n\tOutput(p:count)\nP(b)",
            "expects sample",
        ),
        (
            "function Change() -> int:\n\ta:items[1] = 2\n\treturn int 0\n_ = Change()",
            "Pass its value through a parameter",
        ),
    ] {
        let other = format!(
            "{}{}",
            SCHEMA.replace("sample", "other"),
            INSTANCE
                .replace("sample", "other")
                .replace(" a :=", " b :=")
        );
        rejected(
            &format!("import \"types\" as t\n{SCHEMA}{INSTANCE}{other}{bad}"),
            message,
        );
    }
}

#[test]
fn formatter_preserves_constructor_layout_inside_calls() {
    let source = format!(
        "{SCHEMA}procedure Show(sample p):\n\tOutput(p:count)\nShow(sample(\n\tint count = 1\n\tls<int> items = list<int>{{2}}\n))\n"
    );
    let formatted = formatter::format(&source.replace("\n", "\r\n")).unwrap();
    assert_eq!(formatted, source);
    assert!(check_source(&formatted).is_ok());
    assert_eq!(formatter::format(&formatted).unwrap(), formatted);
}

#[test]
fn constructor_comments_do_not_count_as_indentation() {
    let source = format!(
        "{SCHEMA}/* copy */ sample a := sample(\n\t/* first */ int count = 3\n\tls<int> items = list<int>{{4}}\n)\n_ = a:count"
    );
    let formatted = formatter::format(&source).unwrap();
    assert_eq!(evaluate_checked(&formatted).unwrap(), Value::Int(3));
}
