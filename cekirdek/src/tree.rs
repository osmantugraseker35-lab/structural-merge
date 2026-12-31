use std::cell::{OnceCell, RefCell};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

use crate::lang::Lang;

/// Düğüm türleri bir dilbilgisinde birkaç yüz tanedir, her biri bir kez saklanır.
pub fn intern(name: &str) -> &'static str {
    thread_local!(static NAMES: RefCell<HashSet<&'static str>> = RefCell::default());
    NAMES.with_borrow_mut(|names| {
        names.get(name).copied().unwrap_or_else(|| {
            let name: &'static str = Box::leak(name.into());
            names.insert(name);
            name
        })
    })
}

/// Ayrıştırıcıdan geldiği hâliyle düğüm.
#[derive(Debug, Clone)]
pub struct Raw {
    pub kind: &'static str,
    pub field: Option<&'static str>,
    pub range: Range<usize>,
    pub named: bool,
    /// Dilbilgisinin her yerde kabul ettiği düğüm, genellikle yorum.
    pub extra: bool,
    pub children: Vec<Raw>,
}

/// Üstündeki yorumlarla ve satır sonundaki notla birlikte tek parça sayılan düğüm.
pub const UNIT: &str = "+birim";

#[derive(Debug, Clone)]
pub struct Node {
    pub kind: &'static str,
    pub range: Range<usize>,
    pub named: bool,
    pub extra: bool,
    pub children: Vec<Node>,
    /// Boşluklar dışında aynı olan düğümlerin özeti aynıdır.
    pub hash: u64,
    /// Altındaki yaprak sayısı.
    pub size: u32,
    /// Bildirimin türü ve adı: aynı listede aynı adlı iki düğüm aynı şeyin iki sürümüdür.
    pub key: Option<String>,
    /// Yanındaki bildirimle yer değiştirmesi anlamı bozmaz.
    pub commutes: bool,
    /// Bir ada değer veriyor, o adı kullananla sırası değişemez.
    pub assigns: bool,
    /// Adı metninin kendisi (`use a::b;`).
    pub by_text: bool,
    /// Ayırıcılı listenin öğesi mi, ardından gelen ayırıcı nerede.
    pub element: bool,
    pub sep: Option<Range<usize>>,
    /// Birimde asıl düğümün sırası.
    main: usize,
    leaves: OnceCell<Box<[u32]>>,
}

impl Node {
    /// Yorumlar soyulunca kalan düğüm.
    pub fn core(&self) -> &Node {
        if self.kind == UNIT { &self.children[self.main] } else { self }
    }

    /// Birimin parçaları. Birim olmayan düğüm tek parçalık birimdir.
    pub fn parts(&self) -> &[Node] {
        if self.kind == UNIT { &self.children } else { std::slice::from_ref(self) }
    }

    /// Düğümün ve ardındaki ayırıcının bittiği yer.
    pub fn end(&self) -> usize {
        self.sep.as_ref().map_or(self.range.end, |sep| sep.end.max(self.range.end))
    }

    pub fn with_children(&self, children: Vec<Node>) -> Node {
        let hash = digest((self.kind, children.iter().map(|child| child.hash).collect::<Vec<_>>()));
        Node { children, hash, leaves: OnceCell::new(), ..self.clone() }
    }

    fn leaves(&self) -> &[u32] {
        self.leaves.get_or_init(|| {
            let mut out = Vec::with_capacity(self.size as usize);
            fn walk(node: &Node, out: &mut Vec<u32>) {
                if node.children.is_empty() {
                    out.push(node.hash as u32);
                }
                node.children.iter().for_each(|child| walk(child, out));
            }
            walk(self, &mut out);
            out.sort_unstable();
            out.into()
        })
    }

    /// Ortak yaprakların oranı, 0 ile 1 arası.
    pub fn similarity(&self, other: &Node) -> f32 {
        let (a, b) = (self.leaves(), other.leaves());
        let (mut i, mut j, mut same) = (0, 0, 0);
        while i < a.len() && j < b.len() {
            match a[i].cmp(&b[j]) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
                std::cmp::Ordering::Equal => (i, j, same) = (i + 1, j + 1, same + 1),
            }
        }
        2.0 * same as f32 / (a.len() + b.len()).max(1) as f32
    }
}

/// Boşluklar, ayırıcılar ve yorumların yeri dışında ağacın kendisi.
#[derive(Debug, Default, PartialEq)]
pub struct Shape {
    pub tree: Vec<u64>,
    pub notes: Vec<u64>,
}

impl Shape {
    pub fn add(&mut self, node: &Node) {
        if node.extra {
            self.notes.push(node.hash);
        } else if node.children.is_empty() {
            self.tree.push(node.hash);
        } else if node.kind == UNIT {
            node.children.iter().for_each(|child| self.add(child));
        } else {
            self.tree.push(frame(node.kind));
            node.children.iter().for_each(|child| self.add(child));
            self.tree.push(0);
        }
    }

    pub fn append(&mut self, other: Shape) {
        self.tree.extend(other.tree);
        self.notes.extend(other.notes);
    }
}

pub fn frame(kind: &str) -> u64 {
    digest(kind)
}

pub fn digest(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn node(kind: &'static str, range: Range<usize>, named: bool, children: Vec<Node>, source: &str) -> Node {
    let hash = if children.is_empty() {
        digest((kind, &source[range.clone()]))
    } else {
        digest((kind, children.iter().map(|child| child.hash).collect::<Vec<_>>()))
    };
    Node {
        kind,
        range,
        named,
        hash,
        size: children.iter().map(|child| child.size).sum::<u32>().max(1),
        children,
        key: None,
        commutes: false,
        assigns: false,
        by_text: false,
        extra: false,
        element: false,
        sep: None,
        main: 0,
        leaves: OnceCell::new(),
    }
}

pub fn build(raw: &Raw, source: &str, lang: &Lang) -> Node {
    let blank = |range: Range<usize>| source.get(range).is_none_or(|gap| gap.trim().is_empty());
    let mut end = raw.range.start;
    // Ağaçta görünmeyen metin varsa (dizge içi gibi) düğüm bölünmez.
    let whole = lang.is_atomic(raw.kind)
        || raw.children.iter().any(|child| {
            let covered = blank(end.min(child.range.start)..child.range.start);
            end = child.range.end;
            !covered
        })
        || !raw.children.is_empty() && !blank(end..raw.range.end);
    if whole || raw.children.is_empty() {
        let mut leaf = node(raw.kind, raw.range.clone(), raw.named, Vec::new(), source);
        describe(&mut leaf, raw, source, lang);
        return leaf;
    }

    let list = lang.list(raw.kind);
    let mut open = list.is_some_and(|list| list.after.is_empty());
    let set = lang.sets.contains(&raw.kind);
    let mut children: Vec<Node> = Vec::new();
    let mut lead: Vec<Node> = Vec::new();
    for child in &raw.children {
        // Satır sonunu düğüm sayan dilbilgileri var.
        if child.range.is_empty() || !child.named && source[child.range.clone()].trim().is_empty() {
            continue;
        }
        if let Some(list) = list
            && open
            && (child.kind == list.separator || list.separator == ";" && child.kind == ",")
            && let Some(last) = children.last_mut()
            && last.element
            && last.sep.is_none()
            && lead.is_empty()
        {
            last.sep = Some(child.range.clone());
            continue;
        }
        let mut built = build(child, source, lang);
        if set && child.named {
            built.key = Some(source[child.range.clone()].to_owned());
            built.commutes = true;
        }
        let note = child.extra || lang.leads(child.kind);
        if note {
            let after = children.last().map_or(raw.range.start, Node::end);
            let same_line = !source[after.min(child.range.start)..child.range.start].contains('\n');
            if child.extra && lead.is_empty() && same_line && children.last().is_some_and(|last| last.named) {
                let last = children.pop().unwrap();
                children.push(join(Vec::new(), last, Some(built), source));
            } else {
                flush_apart(&mut lead, &mut children, child.range.start, source);
                lead.push(built);
            }
            continue;
        }
        flush_apart(&mut lead, &mut children, child.range.start, source);
        let mut built = if lead.is_empty() || !child.named {
            children.append(&mut lead);
            built
        } else {
            join(std::mem::take(&mut lead), built, None, source)
        };
        built.element = open && child.named;
        if list.is_some_and(|list| !open && list.after == child.kind) {
            open = true;
        }
        children.push(built);
    }
    children.append(&mut lead);
    if lang.wraps.contains(&raw.kind)
        && let Some(main) = children.pop()
    {
        return join(children, main, None, source);
    }
    let mut out = node(raw.kind, raw.range.clone(), raw.named, children, source);
    describe(&mut out, raw, source, lang);
    out
}

/// Boş satırla ayrılmış yorum alttakine ait değildir.
fn flush_apart(lead: &mut Vec<Node>, children: &mut Vec<Node>, next: usize, source: &str) {
    if let Some(last) = lead.last()
        && source[last.range.end..next].matches('\n').count() + usize::from(source[last.range.clone()].ends_with('\n')) > 1
    {
        children.append(lead);
    }
}

fn join(lead: Vec<Node>, main: Node, tail: Option<Node>, source: &str) -> Node {
    let (key, commutes, assigns, element, sep) = (main.key.clone(), main.commutes, main.assigns, main.element, main.sep.clone());
    let mut index = lead.len();
    let mut children = lead;
    if main.kind == UNIT {
        index += main.main;
        children.extend(main.children);
    } else {
        children.push(Node { sep: None, element: false, ..main });
    }
    children.extend(tail);
    let range = children[0].range.start..children.last().unwrap().range.end;
    Node { key, commutes, assigns, element, sep, main: index, ..node(UNIT, range, true, children, source) }
}

fn describe(out: &mut Node, raw: &Raw, source: &str, lang: &Lang) {
    out.extra = raw.extra;
    if let Some(found) = lang.declares(raw, source) {
        out.commutes = found.commutes && found.key.is_some();
        out.assigns = found.assigns;
        out.by_text = found.by_text;
        out.key = found.key;
    }
}
