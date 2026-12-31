use kaynak_cekirdek::lang::Lang;
use kaynak_cekirdek::parse::parse;
use kaynak_cekirdek::render::{Markers, render};
use kaynak_cekirdek::{How, merge};

fn run(path: &str, base: &str, left: &str, right: &str) -> (String, How) {
    let lang = Lang::for_path(path).unwrap();
    let merged = merge(lang, &|text| parse(lang, text), base, left, right, true);
    let markers = Markers { size: 7, left: "sol".into(), right: "sağ".into(), base: None };
    (render(&merged.pieces, &markers), merged.how)
}

#[track_caller]
fn check(path: &str, base: &str, left: &str, right: &str, expected: &str) {
    let (text, how) = run(path, base, left, right);
    assert_eq!(text, expected);
    assert_eq!(how, How::Tree);
}

#[test]
fn both_add_a_function() {
    check(
        "a.js",
        "function a() {}\n",
        "function a() {}\n\nfunction b() {\n  return 1;\n}\n",
        "function a() {}\n\n// c'yi döner\nfunction c() {}\n",
        "function a() {}\n\nfunction b() {\n  return 1;\n}\n\n// c'yi döner\nfunction c() {}\n",
    );
}

#[test]
fn both_add_an_import_name() {
    check(
        "a.ts",
        "import { a } from 'x';\n",
        "import { a, b } from 'x';\n",
        "import { a, c } from 'x';\n",
        "import { a, b, c } from 'x';\n",
    );
    check(
        "a.py",
        "import os\n",
        "import os\nfrom x import a\n",
        "import os\nfrom x import b\nimport sys\n",
        "import os\nfrom x import a, b\nimport sys\n",
    );
    check("a.rs", "use a::{b};\n", "use a::{b, c};\n", "use a::{b, d};\n", "use a::{b, c, d};\n");
}

#[test]
fn same_line_changes() {
    check("a.js", "f(a, b);\n", "f(x, b);\n", "f(a, y);\n", "f(x, y);\n");
    check(
        "a.py",
        "def f(a, b):\n    return a\n",
        "def f(a, b, c=1):\n    return a\n",
        "def g(a, b):\n    return a\n",
        "def g(a, b, c=1):\n    return a\n",
    );
}

#[test]
fn arguments_depend_on_the_callee() {
    let (text, _) = run("a.js", "p.f(p, a);\n", "p.f(...a);\n", "p.f.f(p, a);\n");
    assert_eq!(text, "<<<<<<< sol\np.f(...a);\n=======\np.f.f(p, a);\n>>>>>>> sağ\n");
    check("a.js", "f(a);\n", "g(a);\n", "f(b);\n", "g(b);\n");
    check("a.js", "x.f(a).g(b);\n", "x.f(a, 1).g(b);\n", "x.f(a).g(b, 2);\n", "x.f(a, 1).g(b, 2);\n");
}

#[test]
fn numbers_in_a_list_are_one_value() {
    let (text, _) = run("a.py", "v = (3, 0, 1)\n", "v = (3, 1, 0, 'a1')\n", "v = (3, 0, 2)\n");
    assert_eq!(text, "<<<<<<< sol\nv = (3, 1, 0, 'a1')\n=======\nv = (3, 0, 2)\n>>>>>>> sağ\n");
    check("a.py", "f(1, 2)\n", "f(0, 2)\n", "f(1, 3)\n", "f(0, 3)\n");
    check("a.json", "{\"a\": [1, \"x\"]}\n", "{\"a\": [2, \"x\"]}\n", "{\"a\": [1, \"y\"]}\n", "{\"a\": [2, \"y\"]}\n");
}

#[test]
fn trailing_commas() {
    check(
        "a.js",
        "x = {\n  a: 1\n};\n",
        "x = {\n  a: 1,\n  b: 2\n};\n",
        "x = {\n  a: 1,\n  c: 3,\n};\n",
        "x = {\n  a: 1,\n  b: 2,\n  c: 3,\n};\n",
    );
    check(
        "a.json",
        "{\n  \"a\": 1\n}\n",
        "{\n  \"a\": 1,\n  \"b\": 2\n}\n",
        "{\n  \"a\": 1,\n  \"c\": 3\n}\n",
        "{\n  \"a\": 1,\n  \"b\": 2,\n  \"c\": 3\n}\n",
    );
}

#[test]
fn line_end_note_stays_after_the_comma() {
    check(
        "a.js",
        "x = [\n  1 // bir\n];\nf(1);\n",
        "x = [\n  1, // bir\n  2 // iki\n];\nf(1);\n",
        "x = [\n  1 // tek\n];\nf(2);\n",
        "x = [\n  1, // tek\n  2 // iki\n];\nf(2);\n",
    );
}

#[test]
fn neighbouring_fields_renamed() {
    check(
        "a.py",
        "class A:\n    tarih: str\n    sehir: str\n",
        "class A:\n    tarih: date\n    sehir: str\n",
        "class A:\n    tarih_i: str\n    sehir_i: str\n",
        "class A:\n    tarih_i: date\n    sehir_i: str\n",
    );
}

#[test]
fn moved_and_changed() {
    check(
        "a.js",
        "function a() {\n  return 1;\n}\n\nfunction b() {\n  return 2;\n}\n",
        "function b() {\n  return 2;\n}\n\nfunction a() {\n  return 1;\n}\n",
        "function a() {\n  return 10;\n}\n\nfunction b() {\n  return 2;\n}\n",
        "function b() {\n  return 2;\n}\n\nfunction a() {\n  return 10;\n}\n",
    );
}

#[test]
fn reformatted_and_changed() {
    check("a.js", "f(a, b);\n", "f(\n  a,\n  b\n);\n", "f(a, c);\n", "f(\n  a,\n  c\n);\n");
}

#[test]
fn real_conflicts_stay() {
    let conflict = "<<<<<<< sol\n  return 2;\n=======\n  return 3;\n>>>>>>> sağ\n";
    check(
        "a.js",
        "function a() {\n  return 1;\n}\nf(1, 2);\n",
        "function a() {\n  return 2;\n}\nf(0, 2);\n",
        "function a() {\n  return 3;\n}\nf(1, 3);\n",
        &format!("function a() {{\n{conflict}}}\nf(0, 3);\n"),
    );
    // İkisi de sona eklemiş ama komutların sırası önemli.
    let (text, _) = run("a.js", "a();\n", "a();\nb();\n", "a();\nc();\n");
    assert_eq!(text, "a();\n<<<<<<< sol\nb();\n=======\nc();\n>>>>>>> sağ\n");
    // Silinen işlev öbür tarafta değişmiş.
    let (text, _) = run("a.js", "function a() { return 1; }\nx();\n", "x();\n", "function a() { return 2; }\nx();\n");
    assert!(text.starts_with("<<<<<<< sol\n"), "{text}");
    // Aynı adı ikisi de başka türlü eklemiş.
    let (text, _) = run("a.js", "x();\n", "x();\nfunction a() { p(); }\n", "x();\nfunction a() { q(); }\n");
    assert!(text.contains("======="), "{text}");
}

#[test]
fn order_matters_when_a_name_is_used() {
    let (text, _) = run("a.py", "x = 0\n", "x = 0\ny = 1\n", "x = 0\nz = y\n");
    assert!(text.contains("======="), "{text}");
    check("a.py", "x = 0\n", "x = 0\ny = 1\n", "x = 0\nz = 2\n", "x = 0\ny = 1\nz = 2\n");
}

#[test]
fn members() {
    check(
        "a.java",
        "class A {\n  int a;\n\n  void f() {}\n}\n",
        "class A {\n  int a;\n  int b;\n\n  void f() {}\n\n  void g() {}\n}\n",
        "class A {\n  int a;\n  int c;\n\n  void f() {}\n\n  void h() {}\n}\n",
        "class A {\n  int a;\n  int b;\n  int c;\n\n  void f() {}\n\n  void g() {}\n\n  void h() {}\n}\n",
    );
    check(
        "a.ts",
        "interface A {\n  a: number;\n}\n",
        "interface A {\n  a: number;\n  b: string;\n}\n",
        "interface A {\n  a: number;\n  c: string;\n}\n",
        "interface A {\n  a: number;\n  b: string;\n  c: string;\n}\n",
    );
    check(
        "a.go",
        "package a\n\ntype A struct {\n\tA int\n}\n",
        "package a\n\ntype A struct {\n\tA int\n\tB int\n}\n",
        "package a\n\ntype A struct {\n\tA int\n\tC int\n}\n",
        "package a\n\ntype A struct {\n\tA int\n\tB int\n\tC int\n}\n",
    );
}
