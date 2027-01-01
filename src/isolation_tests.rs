use super::*;

const GLOBALS: &str = concat!(
    "import \"types\" as types\n",
    "datatable box:\n\tls<int> items\n",
    "int number := 10\n",
    "ls<int> listValue := list<int>{7}\n",
    "box data := box(\n\tls<int> items = list<int>{4}\n)\n",
    "_ = number\n_ = listValue\n_ = data\n_ = types:DeclaredTypeOf(number)\n",
);

#[test]
fn global_reads_and_writes_fail_in_the_checker_and_interpreter() {
    for (statement, name) in [
        ("_ = number", "number"),
        ("number = 2", "number"),
        ("_ = listValue[1]", "listValue"),
        ("listValue[1] = 2", "listValue"),
        ("_ = data:items[1]", "data"),
        ("data:items = list<int>{2}", "data"),
        ("data:items[1] = 2", "data"),
        (r##"_ = "#{number}""##, "number"),
        ("_ = Length(listValue)", "listValue"),
        ("if number > 0:\n\t\t_ = 1", "number"),
        ("_ = types:DeclaredTypeOf(number)", "number"),
        ("_ = types:CurrentTypeOf(data)", "data"),
    ] {
        for (header, ending) in [
            ("function Use() -> int:", "\n\treturn int 1\n_ = Use()"),
            ("procedure Use():", "\nUse()"),
        ] {
            let source = format!("{GLOBALS}{header}\n\t{statement}{ending}");
            let Err(Failure::Static(errors)) = check_source(&source) else {
                panic!("Expected a static error for {source}");
            };
            let message = external_variable(Span::new(1, 1, 1), name).message;
            assert_eq!(errors.len(), 1, "{source}: {errors:?}");
            assert_eq!(errors[0].message, message);

            let program = parse_source(&source).ok().unwrap();
            let error = Interpreter::new().run(&program).unwrap_err();
            assert_eq!(error.message, message, "{source}");
        }
    }
}

#[test]
fn nested_calls_cannot_read_or_write_the_callers_locals() {
    for inner in ["_ = local", "local = 99"] {
        for (header, call, finish, end) in [
            (
                "function Inner() -> int:",
                "_ = Inner()",
                "\n\treturn int 1",
                "_ = Outer()",
            ),
            ("procedure Inner():", "Inner()", "", "Outer()"),
        ] {
            let outer = header.replace("Inner", "Outer");
            let source = format!(
                "{header}\n\t{inner}{finish}\n{outer}\n\tint local := 7\n\t{call}\n\t_ = local{finish}\n{end}"
            );
            let Err(Failure::Static(errors)) = check_source(&source) else {
                panic!("Expected a static error for {source}");
            };
            assert!(
                errors
                    .iter()
                    .any(|error| error.message == "Undefined variable 'local'")
            );
            let program = parse_source(&source).ok().unwrap();
            assert_eq!(
                Interpreter::new().run(&program).unwrap_err().message,
                "Undefined variable 'local'"
            );
        }
    }
}

#[test]
fn local_frames_allow_modules_datatables_and_arguments_by_value() {
    let source = concat!(
        "import \"types\" as types\n",
        "datatable box:\n\tls<int> items\n",
        "function Update(box item) -> box:\n",
        "\tif types:DeclaredTypeOf(item) == types:CurrentTypeOf(item):\n",
        "\t\tint local := item:items[1]\n",
        "\t\titem:items[1] = local + 1\n",
        "\treturn box item\n",
        "procedure Adjust(box item):\n\titem = Update(item)\n",
        "\t_ = \"#{item:items[1]}\"\n",
        "box original := box(\n\tls<int> items = list<int>{7}\n)\n",
        "Adjust(original)\n",
        "box changed := Update(original)\n",
        "_ = changed:items[1] + original:items[1]",
    );
    assert_eq!(evaluate_checked(source).unwrap(), Value::Int(15));
}

#[test]
fn isolation_preserves_the_existing_no_shadowing_rule() {
    let source = "int same := 1\nfunction F(int same) -> int:\n\treturn int same\n_ = F(same)";
    let Err(Failure::Static(errors)) = check_source(source) else {
        panic!("Expected the parameter name conflict to be rejected");
    };
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("already declared in an outer scope"))
    );
}
