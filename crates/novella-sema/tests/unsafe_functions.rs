//! 调用方安全契约在函数值、泛型、协议和动态派发中的完整性。

use novella_sema::{OverlayLoader, SemaResult, TypeView, analyze_with};
use std::{collections::HashMap, path::PathBuf};

fn analyze(source: &str) -> SemaResult {
    let main = PathBuf::from("/novella-unsafe-contract/main.nov");
    let mut loader = OverlayLoader::new(HashMap::from([(
        main.clone(),
        format!("@no_std;\n@no_main;\n{source}"),
    )]));
    analyze_with(&mut loader, &main)
}

fn diagnostics(result: &SemaResult) -> Vec<&novella_core::diagnostic::Diagnostic> {
    result
        .diagnostics
        .modules
        .iter()
        .flat_map(|module| &module.diagnostics)
        .chain(&result.diagnostics.global)
        .collect()
}

fn assert_clean(source: &str) -> SemaResult {
    let result = analyze(source);
    assert!(
        !result.diagnostics.has_errors(),
        "{source}\n{:?}",
        diagnostics(&result)
    );
    result
}

fn assert_code(source: &str, code: &str) {
    let result = analyze(source);
    assert!(
        result
            .diagnostics
            .modules
            .iter()
            .flat_map(|m| &m.diagnostics)
            .chain(&result.diagnostics.global)
            .any(|diagnostic| diagnostic.code.as_deref() == Some(code)),
        "{source}\n应含{code}，实际{:?}",
        diagnostics(&result)
    );
}

#[test]
fn unsafe_calls_require_explicit_blocks_in_all_function_value_routes() {
    let declaration =
        "unsafe func danger() -> int { return 7; } type Callback = unsafe func () -> int;";
    for route in [
        "danger();",
        "let f = danger; f();",
        "let f: Callback = danger; f();",
        "let items = [danger]; items[0]();",
        "let pair = (danger, 1); pair[0]();",
        "let object = {run: danger}; object.run();",
        "let f = identity(danger); f();",
        "let f = true ? danger : danger; f();",
    ] {
        let source = format!(
            "{declaration} func identity<T>(value: T) -> T {{ return value; }} func test() {{ {route} }}"
        );
        assert_code(&source, "NVL3004");
        assert_clean(&format!(
            "{declaration} func identity<T>(value: T) -> T {{ return value; }} func test() {{ unsafe {{ {route} }} }}"
        ));
    }
    assert_code(
        "extern func foreign() -> int; func test() { let f = foreign; f(); }",
        "NVL3004",
    );
    assert_code("unsafe func read(p: int*) -> int { return *p; }", "NVL3004");
    assert_code(
        "unsafe func danger() {} unsafe func outer() { danger(); }",
        "NVL3004",
    );
    assert_code(
        "unsafe func danger() {} func test() { unsafe { let later = () => danger(); } }",
        "NVL3004",
    );
}

#[test]
fn unsafe_cannot_be_erased_by_assignments_casts_or_nested_signatures() {
    for operation in [
        "let f: func () -> int = danger;",
        "let f = danger as func () -> int;",
        "let items: (func () -> int)[1] = [danger];",
        "takes(danger);",
        "let f: func () -> int = identity(danger);",
        "let f: func () -> int = true ? danger : danger;",
        "let f: func () -> int = danger ?? safe;",
    ] {
        assert_code(
            &format!(
                r#"
unsafe func danger() -> int {{ return 7; }}
func safe() -> int {{ return 1; }}
func identity<T>(value: T) -> T {{ return value; }}
func takes(f: func () -> int) {{}}
func test() {{ {operation} }}
"#
            ),
            "NVL3002",
        );
    }
    assert_code(
        "unsafe func danger() -> int { return 7; } func factory() -> unsafe func () -> int { return danger; } func test() { let f: func () -> func () -> int = factory; }",
        "NVL3002",
    );
    assert_code(
        "extern func foreign() -> int; func test() { let f: func () -> int = foreign; }",
        "NVL3002",
    );
    assert_clean(
        "func safe() -> int { return 1; } func test() { let a: unsafe func () -> int = safe; let b = safe as unsafe func () -> int; unsafe { a(); b(); } }",
    );
}

#[test]
fn methods_dynamic_traits_and_bounds_preserve_contracts() {
    for call in ["s.run();", "let f = s.run; f();", "let f = S.work; f();"] {
        assert_code(
            &format!(
                "struct S {{ pub unsafe func run(self) -> int {{ return 1; }} pub static unsafe func work() -> int {{ return 2; }} }} func test() {{ let s = S{{}}; {call} }}"
            ),
            "NVL3004",
        );
    }
    assert_code(
        "trait Run { unsafe func run(self) -> int; } struct S(Run) { pub unsafe func run(self) -> int { return 3; } } func test() { let s: dyn Run = S{}; s.run(); }",
        "NVL3004",
    );
    assert_code(
        "trait Run { unsafe func run(self) -> int; } func invoke<T: Run>(value: T) -> int { return value.run(); }",
        "NVL3004",
    );
    assert_code(
        "trait Run { func run(self) -> int; } struct S(Run) { pub unsafe func run(self) -> int { return 3; } }",
        "NVL3003",
    );
    assert_code(
        "class Base { pub func run(self) -> int { return 1; } } class Child(Base) { pub unsafe func run(self) -> int { return 2; } }",
        "NVL3004",
    );
    assert_clean(
        "trait Run { unsafe func run(self) -> int; } struct S(Run) { pub func run(self) -> int { return 3; } } func test() { let s: dyn Run = S{}; unsafe { s.run(); } }",
    );
}

#[test]
fn implicit_protocol_calls_obey_unsafe_contracts() {
    for (declarations, call) in [
        (
            "class C { pub unsafe func __init(self) {} }",
            "let c = new C();",
        ),
        (
            "struct C { pub unsafe func __getitem(self, key: int) -> int { return key; } }",
            "let c = C{}; let n = c[0];",
        ),
        (
            "struct C { pub unsafe func __setitem(self, key: int, value: int) -> void {} }",
            "let c = C{}; c[0] = 1;",
        ),
        (
            "struct C { pub unsafe func __add(self, rhs: int) -> int { return rhs; } }",
            "let c = C{}; let n = c + 1;",
        ),
        (
            "class C { pub unsafe func __enter(self) {} pub func __exit(self) {} }",
            "let c = new C(); with c {}",
        ),
        (
            "class C { pub func __enter(self) {} pub unsafe func __exit(self) {} }",
            "let c = new C(); with c {}",
        ),
        (
            "struct C { pub unsafe func iter(self) -> C { return C{}; } pub func hasNext(self) -> boolean { return false; } pub func next(self) -> int { return 1; } }",
            "let c = C{}; for (value in c) {}",
        ),
        (
            "struct C { pub func iter(self) -> C { return C{}; } pub unsafe func hasNext(self) -> boolean { return false; } pub func next(self) -> int { return 1; } }",
            "let c = C{}; for (value in c) {}",
        ),
        (
            "struct C { pub func iter(self) -> C { return C{}; } pub func hasNext(self) -> boolean { return false; } pub unsafe func next(self) -> int { return 1; } }",
            "let c = C{}; for (value in c) {}",
        ),
    ] {
        assert_code(
            &format!("{declarations} func test() {{ {call} }}"),
            "NVL3004",
        );
        assert_clean(&format!(
            "{declarations} func test() {{ unsafe {{ {call} }} }}"
        ));
    }
    assert_code("class C { pub unsafe func __destroy(self) {} }", "NVL3004");
}

#[test]
fn reexports_aliases_and_public_type_views_keep_effective_safety() {
    let directory = PathBuf::from("/novella-unsafe-import");
    let main = directory.join("main.nov");
    let mut loader = OverlayLoader::new(HashMap::from([
        (
            main.clone(),
            "@no_std; @no_main; from \"bridge\" import danger; func test() { danger(); }".into(),
        ),
        (
            directory.join("bridge.nov"),
            "pub from \"source\" import danger;".into(),
        ),
        (
            directory.join("source.nov"),
            "pub unsafe func danger() -> int { return 7; }".into(),
        ),
    ]));
    let result = analyze_with(&mut loader, &main);
    assert!(
        result
            .diagnostics
            .modules
            .iter()
            .flat_map(|m| &m.diagnostics)
            .any(|d| d.code.as_deref() == Some("NVL3004")),
        "{:?}",
        diagnostics(&result)
    );
    let result = assert_clean(
        "unsafe func danger() {} extern func foreign(); func safe() {} func test() { let a = danger; let b = foreign; let c = safe; }",
    );
    for name in ["danger", "foreign", "safe"] {
        let function = result
            .modules
            .get(0)
            .unwrap()
            .program
            .items
            .iter()
            .find_map(|item| match item {
                novella_ast::program::Item::Function(function) if function.name == name => {
                    Some(function)
                }
                _ => None,
            })
            .unwrap();
        let TypeView::Function(view) = result.declaration_types.get(0, function.span).unwrap()
        else {
            panic!("应为函数视图");
        };
        assert_eq!(view.is_unsafe, name != "safe");
    }
}
