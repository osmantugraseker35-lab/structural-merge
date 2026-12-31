use crate::tree::Raw;

/// Ayırıcılı liste: öğeler `after`dan sonra başlar.
#[derive(Debug, Clone, Copy)]
pub struct List {
    pub after: &'static str,
    pub separator: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub enum Name {
    /// Alan yolları: `a.b`, `@tür` adlı alan yerine türü verilen ilk çocuk demektir.
    Path(&'static [&'static str]),
    /// İçindeki bildirimin adı (`export function f`).
    Inner,
    /// Metnin kendisi.
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Moves {
    Always,
    Never,
    /// Yüklenirken bir şey çağırmıyorsa.
    IfQuiet,
}

pub struct Declared {
    pub key: Option<String>,
    pub commutes: bool,
    pub assigns: bool,
    pub by_text: bool,
}

#[derive(Debug)]
pub struct Lang {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
    pub atomic: &'static [&'static str],
    /// Ardındaki bildirime ait sayılan, yorum olmayan düğümler (Rust'ta `#[...]`).
    pub leads: &'static [&'static str],
    /// Asıl bildirimi son çocuğu olan sarmalayıcılar (Python'da süslenmiş işlev).
    pub wraps: &'static [&'static str],
    pub lists: &'static [(&'static str, &'static str, &'static str)],
    /// Öğelerinin sırası önemsiz, adı kendisi olan listeler.
    pub sets: &'static [&'static str],
    pub declares: &'static [(&'static str, Name, Moves)],
    pub calls: &'static [&'static str],
    /// Gövdesi yüklenirken çalışmayan düğümler.
    pub lazy: &'static [&'static str],
}

fn text<'a>(raw: &Raw, source: &'a str) -> &'a str {
    &source[raw.range.clone()]
}

fn follow<'a>(raw: &'a Raw, path: &str) -> Option<&'a Raw> {
    path.split('.').try_fold(raw, |at, step| {
        at.children.iter().find(|child| match step.strip_prefix('@') {
            Some(kind) => child.kind == kind,
            None => child.field == Some(step),
        })
    })
}

impl Lang {
    pub fn is_atomic(&self, kind: &str) -> bool {
        self.atomic.contains(&kind)
    }

    pub fn leads(&self, kind: &str) -> bool {
        self.leads.contains(&kind)
    }

    pub fn list(&self, kind: &str) -> Option<List> {
        let (_, after, separator) = self.lists.iter().find(|(name, ..)| *name == kind)?;
        Some(List { after, separator })
    }

    /// Bildirimse adı ve komşusuyla yer değiştirip değiştiremeyeceği.
    pub fn declares(&self, raw: &Raw, source: &str) -> Option<Declared> {
        let (kind, name, moves) = self.declares.iter().find(|(kind, ..)| *kind == raw.kind)?;
        if let Name::Inner = name {
            let inner = raw.children.iter().rev().find_map(|child| self.declares(child, source))?;
            return Some(Declared { key: inner.key.map(|key| format!("{kind} {key}")), ..inner });
        }
        let key = match name {
            Name::Text => Some(text(raw, source).to_owned()),
            Name::Path(paths) => {
                let parts: Vec<&str> = paths.iter().filter_map(|path| follow(raw, path)).map(|part| text(part, source)).collect();
                // `get x` ile `set x`, `static x` ile `x` ayrı üyelerdir.
                let marks = raw.children.iter().filter(|child| matches!(child.kind, "get" | "set" | "static"));
                let marks: String = marks.map(|mark| format!("{} ", mark.kind)).collect();
                (!parts.is_empty()).then(|| format!("{marks}{}", parts.join(" ")))
            }
            Name::Inner => None,
        };
        Some(Declared {
            key: key.map(|key| format!("{kind} {}", key.split_whitespace().collect::<Vec<_>>().join(" "))),
            commutes: *moves == Moves::Always || *moves == Moves::IfQuiet && self.quiet(raw, source),
            assigns: *moves == Moves::IfQuiet,
            by_text: matches!(name, Name::Text),
        })
    }

    fn quiet(&self, raw: &Raw, source: &str) -> bool {
        if self.lazy.contains(&raw.kind) {
            return true;
        }
        let call = self.calls.contains(&raw.kind) && !raw.children.first().is_some_and(|callee| text(callee, source) == "require");
        !call && raw.children.iter().all(|child| self.quiet(child, source))
    }

    pub fn for_path(path: &str) -> Option<&'static Lang> {
        let (_, extension) = path.rsplit(['/', '\\']).next()?.rsplit_once('.')?;
        LANGS.iter().find(|lang| lang.extensions.contains(&extension)).copied()
    }

    pub fn by_name(name: &str) -> Option<&'static Lang> {
        LANGS.iter().find(|lang| lang.name == name).copied()
    }
}

use Moves::{Always, IfQuiet, Never};
use Name::{Inner, Path, Text};

pub static LANGS: &[&Lang] = &[&JAVASCRIPT, &TYPESCRIPT, &TSX, &PYTHON, &RUST, &JAVA, &GO, &CSHARP, &JSON];

const JS_ATOMIC: &[&str] = &["string", "regex", "comment", "jsx_text"];
const JS_LISTS: &[(&str, &str, &str)] = &[
    ("object", "{", ","),
    ("object_pattern", "{", ","),
    ("array", "[", ","),
    ("array_pattern", "[", ","),
    ("arguments", "(", ","),
    ("formal_parameters", "(", ","),
    ("named_imports", "{", ","),
    ("export_clause", "{", ","),
    ("type_arguments", "<", ","),
    ("type_parameters", "<", ","),
    ("tuple_type", "[", ","),
    ("enum_body", "{", ","),
    ("object_type", "{", ";"),
    ("interface_body", "{", ";"),
    ("class_body", "{", ";"),
];
const JS_DECLARES: &[(&str, Name, Moves)] = &[
    ("function_declaration", Path(&["name"]), Always),
    ("generator_function_declaration", Path(&["name"]), Always),
    ("class_declaration", Path(&["name"]), Always),
    ("abstract_class_declaration", Path(&["name"]), Always),
    ("interface_declaration", Path(&["name"]), Always),
    ("type_alias_declaration", Path(&["name"]), Always),
    ("enum_declaration", Path(&["name"]), Always),
    ("function_signature", Path(&["name", "parameters"]), Always),
    ("internal_module", Path(&["name"]), Always),
    ("method_definition", Path(&["name"]), Always),
    ("method_signature", Path(&["name", "parameters"]), Always),
    ("abstract_method_signature", Path(&["name", "parameters"]), Always),
    ("property_signature", Path(&["name"]), Always),
    ("public_field_definition", Path(&["name"]), Always),
    ("field_definition", Path(&["property"]), Always),
    ("lexical_declaration", Path(&["@variable_declarator.name"]), IfQuiet),
    ("variable_declaration", Path(&["@variable_declarator.name"]), IfQuiet),
    ("variable_declarator", Path(&["name"]), Never),
    ("import_statement", Path(&["source"]), Always),
    ("import_specifier", Text, Always),
    ("export_specifier", Text, Always),
    ("export_statement", Inner, Always),
    ("pair", Path(&["key"]), Always),
    ("shorthand_property_identifier", Text, Always),
    ("shorthand_property_identifier_pattern", Text, Always),
    ("pair_pattern", Path(&["key"]), Always),
    ("jsx_attribute", Path(&["@property_identifier"]), Always),
    ("enum_assignment", Path(&["name"]), Always),
];
const JS_CALLS: &[&str] = &["call_expression", "new_expression", "await_expression"];
const JS_LAZY: &[&str] = &[
    "function_expression",
    "arrow_function",
    "class",
    "class_declaration",
    "function_declaration",
    "method_definition",
    "generator_function",
];

pub static JAVASCRIPT: Lang = Lang {
    name: "javascript",
    extensions: &["js", "mjs", "cjs", "jsx"],
    atomic: JS_ATOMIC,
    leads: &[],
    wraps: &[],
    lists: JS_LISTS,
    sets: &[],
    declares: JS_DECLARES,
    calls: JS_CALLS,
    lazy: JS_LAZY,
};
pub static TYPESCRIPT: Lang = Lang { name: "typescript", extensions: &["ts", "mts", "cts"], ..JAVASCRIPT };
pub static TSX: Lang = Lang { name: "tsx", extensions: &["tsx"], ..JAVASCRIPT };

pub static PYTHON: Lang = Lang {
    name: "python",
    extensions: &["py", "pyi"],
    atomic: &["string", "comment", "concatenated_string"],
    leads: &[],
    wraps: &["decorated_definition"],
    lists: &[
        ("argument_list", "(", ","),
        ("parameters", "(", ","),
        ("list", "[", ","),
        ("dictionary", "{", ","),
        ("set", "{", ","),
        ("tuple", "(", ","),
        ("import_from_statement", "import", ","),
    ],
    sets: &[],
    declares: &[
        ("function_definition", Path(&["name"]), Always),
        ("class_definition", Path(&["name"]), Always),
        ("import_statement", Text, Always),
        ("import_from_statement", Path(&["module_name"]), Always),
        ("future_import_statement", Text, Always),
        ("expression_statement", Path(&["@assignment.left"]), IfQuiet),
        ("dotted_name", Text, Always),
        ("aliased_import", Text, Always),
        ("keyword_argument", Path(&["name"]), Always),
        ("pair", Path(&["key"]), Always),
    ],
    calls: &["call", "await"],
    lazy: &["lambda", "function_definition"],
};

pub static RUST: Lang = Lang {
    name: "rust",
    extensions: &["rs"],
    atomic: &["string_literal", "raw_string_literal", "line_comment", "block_comment", "char_literal"],
    leads: &["attribute_item"],
    wraps: &[],
    lists: &[
        ("use_list", "{", ","),
        ("arguments", "(", ","),
        ("parameters", "(", ","),
        ("array_expression", "[", ","),
        ("tuple_expression", "(", ","),
        ("tuple_type", "(", ","),
        ("type_arguments", "<", ","),
        ("type_parameters", "<", ","),
        ("field_declaration_list", "{", ","),
        ("enum_variant_list", "{", ","),
        ("field_initializer_list", "{", ","),
        ("struct_pattern", "{", ","),
    ],
    sets: &["use_list"],
    declares: &[
        ("function_item", Path(&["name"]), Always),
        ("function_signature_item", Path(&["name"]), Always),
        ("struct_item", Path(&["name"]), Always),
        ("enum_item", Path(&["name"]), Always),
        ("union_item", Path(&["name"]), Always),
        ("trait_item", Path(&["name"]), Always),
        ("impl_item", Path(&["trait", "type"]), Always),
        ("mod_item", Path(&["name"]), Always),
        ("const_item", Path(&["name"]), Always),
        ("static_item", Path(&["name"]), Always),
        ("type_item", Path(&["name"]), Always),
        ("associated_type", Path(&["name"]), Always),
        ("extern_crate_declaration", Path(&["name"]), Always),
        ("use_declaration", Text, Always),
        ("field_declaration", Path(&["name"]), Always),
        ("enum_variant", Path(&["name"]), Always),
        ("field_initializer", Path(&["field"]), Always),
        ("shorthand_field_initializer", Text, Always),
        ("let_declaration", Path(&["pattern"]), Never),
        ("match_arm", Path(&["pattern"]), Never),
    ],
    calls: &["call_expression", "macro_invocation"],
    lazy: &["closure_expression"],
};

pub static JAVA: Lang = Lang {
    name: "java",
    extensions: &["java"],
    atomic: &["string_literal", "line_comment", "block_comment", "character_literal"],
    leads: &[],
    wraps: &[],
    lists: &[
        ("argument_list", "(", ","),
        ("formal_parameters", "(", ","),
        ("array_initializer", "{", ","),
        ("type_arguments", "<", ","),
        ("type_parameters", "<", ","),
        ("annotation_argument_list", "(", ","),
        ("enum_body", "{", ","),
        ("type_list", "", ","),
        ("throws", "throws", ","),
    ],
    sets: &["type_list", "throws", "modifiers"],
    declares: &[
        ("method_declaration", Path(&["name", "parameters"]), Always),
        ("constructor_declaration", Path(&["name", "parameters"]), Always),
        ("class_declaration", Path(&["name"]), Always),
        ("interface_declaration", Path(&["name"]), Always),
        ("enum_declaration", Path(&["name"]), Always),
        ("record_declaration", Path(&["name"]), Always),
        ("annotation_type_declaration", Path(&["name"]), Always),
        ("field_declaration", Path(&["declarator.name"]), Always),
        ("constant_declaration", Path(&["declarator.name"]), Always),
        ("import_declaration", Text, Always),
        ("enum_constant", Path(&["name"]), Always),
        ("element_value_pair", Path(&["key"]), Always),
        ("local_variable_declaration", Path(&["declarator.name"]), Never),
    ],
    calls: &["method_invocation", "object_creation_expression"],
    lazy: &["lambda_expression"],
};

pub static GO: Lang = Lang {
    name: "go",
    extensions: &["go"],
    atomic: &["interpreted_string_literal", "raw_string_literal", "comment", "rune_literal"],
    leads: &[],
    wraps: &[],
    lists: &[("argument_list", "(", ","), ("parameter_list", "(", ","), ("literal_value", "{", ","), ("type_arguments", "[", ",")],
    sets: &[],
    declares: &[
        ("function_declaration", Path(&["name"]), Always),
        ("method_declaration", Path(&["receiver", "name"]), Always),
        ("type_declaration", Path(&["@type_spec.name"]), Always),
        ("type_spec", Path(&["name"]), Always),
        ("import_spec", Text, Always),
        ("import_declaration", Text, Always),
        ("var_declaration", Path(&["@var_spec.name"]), IfQuiet),
        ("const_declaration", Path(&["@const_spec.name"]), Always),
        ("var_spec", Path(&["name"]), Always),
        ("const_spec", Path(&["name"]), Never),
        ("field_declaration", Path(&["name"]), Always),
        ("method_elem", Path(&["name"]), Always),
        ("keyed_element", Path(&["@literal_element"]), Always),
        ("short_var_declaration", Path(&["left"]), Never),
    ],
    calls: &["call_expression"],
    lazy: &["func_literal"],
};

pub static CSHARP: Lang = Lang {
    name: "csharp",
    extensions: &["cs"],
    atomic: &["string_literal", "verbatim_string_literal", "raw_string_literal", "comment", "character_literal"],
    leads: &[],
    wraps: &[],
    lists: &[
        ("argument_list", "(", ","),
        ("parameter_list", "(", ","),
        ("initializer_expression", "{", ","),
        ("type_argument_list", "<", ","),
        ("type_parameter_list", "<", ","),
        ("attribute_argument_list", "(", ","),
        ("enum_member_declaration_list", "{", ","),
        ("base_list", ":", ","),
    ],
    sets: &["base_list"],
    declares: &[
        ("method_declaration", Path(&["name", "parameters"]), Always),
        ("constructor_declaration", Path(&["name", "parameters"]), Always),
        ("class_declaration", Path(&["name"]), Always),
        ("interface_declaration", Path(&["name"]), Always),
        ("struct_declaration", Path(&["name"]), Always),
        ("record_declaration", Path(&["name"]), Always),
        ("enum_declaration", Path(&["name"]), Always),
        ("delegate_declaration", Path(&["name"]), Always),
        ("namespace_declaration", Path(&["name"]), Always),
        ("property_declaration", Path(&["name"]), Always),
        ("field_declaration", Path(&["@variable_declaration.@variable_declarator.name"]), Always),
        ("event_field_declaration", Path(&["@variable_declaration.@variable_declarator.name"]), Always),
        ("using_directive", Text, Always),
        ("attribute_list", Text, Always),
        ("enum_member_declaration", Path(&["name"]), Always),
        ("local_declaration_statement", Path(&["@variable_declaration.@variable_declarator.name"]), Never),
    ],
    calls: &["invocation_expression", "object_creation_expression"],
    lazy: &["lambda_expression"],
};

pub static JSON: Lang = Lang {
    name: "json",
    extensions: &["json"],
    atomic: &["string"],
    leads: &[],
    wraps: &[],
    lists: &[("object", "{", ","), ("array", "[", ",")],
    sets: &[],
    declares: &[("pair", Path(&["key"]), Always)],
    calls: &[],
    lazy: &[],
};
