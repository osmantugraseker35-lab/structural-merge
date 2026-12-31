use tree_sitter::{Language, Parser, TreeCursor};

use crate::lang::Lang;
use crate::tree::{Raw, intern};

pub fn grammar(lang: &Lang) -> Language {
    match lang.name {
        "javascript" => tree_sitter_javascript::LANGUAGE.into(),
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "python" => tree_sitter_python::LANGUAGE.into(),
        "rust" => tree_sitter_rust::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "csharp" => tree_sitter_c_sharp::LANGUAGE.into(),
        "json" => tree_sitter_json::LANGUAGE.into(),
        other => unreachable!("{other} için dilbilgisi yok"),
    }
}

/// Sözdizimi bozuksa ağaç vermez.
pub fn parse(lang: &Lang, source: &str) -> Option<Raw> {
    let language = grammar(lang);
    let mut parser = Parser::new();
    parser.set_language(&language).ok()?;
    let tree = parser.parse(source, None)?;
    (!tree.root_node().has_error()).then(|| read(&mut tree.walk(), &language))
}

fn read(cursor: &mut TreeCursor, language: &Language) -> Raw {
    let node = cursor.node();
    let field = cursor.field_id().and_then(|id| language.field_name_for_id(id.get())).map(intern);
    let mut children = Vec::with_capacity(node.child_count() as usize);
    if cursor.goto_first_child() {
        loop {
            children.push(read(cursor, language));
            if !cursor.goto_next_sibling() {
                break;
            }
        }
        cursor.goto_parent();
    }
    Raw { kind: intern(node.kind()), field, range: node.byte_range(), named: node.is_named(), extra: node.is_extra(), children }
}
