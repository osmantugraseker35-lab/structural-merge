use std::collections::HashMap;
use std::ops::Range;

use crate::align::{Match, align, common};
use crate::lang::{Lang, List};
use crate::lines::{self, Hunk};
use crate::render::{Conflict, Piece, Side, choose};
use crate::tree::{Node, Shape, UNIT, frame};

const B: usize = 0;
const L: usize = 1;
const R: usize = 2;

/// Birleşen parçanın metni ve ağaçta olması gereken biçimi.
#[derive(Debug, Default)]
pub struct Out {
    pub pieces: Vec<Piece>,
    pub shape: Shape,
    /// Satır satır birleşen yer varsa biçim önceden bilinmez.
    pub loose: bool,
}

impl Out {
    fn text(&mut self, text: impl Into<String>) {
        self.pieces.push(Piece::Text(text.into()));
    }

    fn append(&mut self, other: Out) {
        self.pieces.extend(other.pieces);
        self.shape.append(other.shape);
        self.loose |= other.loose;
    }

    fn has_sep(&self) -> bool {
        self.pieces.iter().any(|piece| matches!(piece, Piece::Sep(_)))
    }
}

/// Bir sürümdeki kardeş düğümler.
#[derive(Clone, Copy)]
struct Row<'a> {
    source: &'a str,
    nodes: &'a [Node],
    start: usize,
    end: usize,
    /// Öğeyle satır sonu notu arasında kalan ayırıcının bittiği yer.
    skip: usize,
}

impl<'a> Row<'a> {
    fn of(source: &'a str, node: &'a Node, nodes: &'a [Node]) -> Self {
        let skip = if node.kind == UNIT { node.sep.as_ref().map_or(0, |sep| sep.end) } else { 0 };
        Row { source, nodes, start: node.range.start, end: node.range.end, skip }
    }

    fn before(&self, at: usize) -> usize {
        if at == 0 { self.start } else { self.nodes[at - 1].end() }
    }

    fn gap(&self, at: usize) -> &'a str {
        let end = self.nodes.get(at).map_or(self.end, |node| node.range.start);
        let start = self.before(at);
        let start = if (start..=end).contains(&self.skip) { self.skip } else { start };
        self.source.get(start..end).unwrap_or("")
    }

    fn first(&self, at: usize) -> bool {
        at == 0 || !self.nodes[at - 1].named
    }

    /// Düğümün yeni komşularının yanına uygun boşluk. `gone`: önündeki düğüm sonuçta yok.
    fn placed(&self, at: usize, first: bool, gone: impl Fn(usize) -> bool) -> &'a str {
        match (self.first(at), first) {
            (true, false) if self.nodes.get(at + 1).is_some_and(|next| next.named) => self.gap(at + 1),
            (false, true) => (0..at).rev().find(|&k| self.first(k)).map_or("", |k| self.gap(k)),
            _ => {
                let above = (0..at).rev().take_while(|&k| gone(k)).filter(|&k| !self.first(k)).map(|k| self.gap(k));
                above.fold(self.gap(at), |best, gap| if gap.matches('\n').count() > best.matches('\n').count() { gap } else { best })
            }
        }
    }

    fn section(&self, range: &Range<usize>) -> Range<usize> {
        if range.is_empty() { 0..0 } else { self.before(range.start)..self.nodes[range.end - 1].end() }
    }
}

struct Item<'a> {
    gap: String,
    out: Out,
    /// Satır satır birleşen bölümde yoktur.
    node: Option<&'a Node>,
}

type Maps<'m> = &'m [Match; 2];

pub struct Merger<'a> {
    pub lang: &'a Lang,
    /// Satır satır birleştirme yarım yapı bırakmışsa çakışan bölüm bütün bırakılır.
    pub whole: bool,
}

fn pick3<T: PartialEq + Copy>(base: T, left: T, right: T) -> T {
    if left == base { right } else { left }
}

fn same(a: &[Node], b: &[Node]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.hash == y.hash)
}

/// Ağacın çözemediği yer git gibi satır satır birleşir.
fn by_lines(base: &str, left: &str, right: &str, keep: bool) -> Out {
    let whole =
        |base: &str, left: &str, right: &str| Piece::Conflict(Conflict { base: base.into(), left: left.into(), right: right.into() });
    let mut out = Out { loose: true, ..Out::default() };
    if keep || ![base, left, right].iter().any(|text| text.contains('\n')) {
        out.pieces.push(whole(base, left, right));
        return out;
    }
    let ended = [base, left, right].map(|text| format!("{text}\n"));
    let hunks = lines::merge(&ended[0], &ended[1], &ended[2]);
    // Sondaki eklenen satır sonu ancak son parça ortaksa geri alınabilir.
    if let Some(Hunk::Conflict { .. }) = hunks.last()
        && hunks.len() == 1
    {
        out.pieces.push(whole(base, left, right));
        return out;
    }
    let count = hunks.len();
    for (at, hunk) in hunks.into_iter().enumerate() {
        let cut = |lines: Vec<&str>| {
            let text = lines.concat();
            if at + 1 == count { text.strip_suffix('\n').map(str::to_owned).unwrap_or(text) } else { text }
        };
        out.pieces.push(match hunk {
            Hunk::Same(lines) => Piece::Text(cut(lines)),
            Hunk::Conflict { base, left, right } => Piece::Conflict(Conflict { base: cut(base), left: cut(left), right: cut(right) }),
        });
    }
    out
}

/// Sayı listesi tek bir değerdir (sürüm, renk, nokta): iki tarafın değiştirdiği sayılardan üçüncü bir değer çıkmaz.
fn numbers(sources: [&str; 3], nodes: [&Node; 3]) -> bool {
    if ARGUMENTS.contains(&nodes[B].kind) {
        return false;
    }
    let [b, l, r] = [B, L, R].map(|v| {
        let elements = nodes[v].children.iter().filter(|node| node.element);
        elements.map(|node| &sources[v][node.core().range.clone()]).collect::<Vec<_>>()
    });
    let number = |text: &str| text.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit());
    let changed = |side: &[&str]| b.iter().zip(side).any(|(old, new)| number(old) && old != new);
    changed(&l) && changed(&r)
}

/// Aynı ad, sürümlerin hiçbirinde olmadığı kadar çok geçiyor.
const ARGUMENTS: [&str; 2] = ["arguments", "argument_list"];

/// Argüman sayısı çağrılan işleve bağlıdır: bir taraf birini, öteki taraf ötekini değiştirdiyse sonuç tahmin olur.
fn misfit(nodes: [&Node; 3]) -> bool {
    fn names(nodes: &[Node], out: &mut Vec<u64>) {
        for node in nodes.iter().filter(|node| !ARGUMENTS.contains(&node.kind)) {
            if node.children.is_empty() { out.push(node.hash) } else { names(&node.children, out) }
        }
    }
    let calls = nodes.map(|node| {
        let (last, callee) = node.children.split_last().filter(|(last, _)| ARGUMENTS.contains(&last.kind))?;
        let mut out = Vec::new();
        names(callee, &mut out);
        Some((out, last.children.iter().filter(|node| node.element).count()))
    });
    let [Some(b), Some(l), Some(r)] = calls else { return false };
    l.0 != b.0 && r.0 == b.0 && r.1 != b.1 || r.0 != b.0 && l.0 == b.0 && l.1 != b.1
}

fn doubled(items: &[Item], rows: &[Row; 3]) -> bool {
    fn count<'x>(nodes: impl Iterator<Item = &'x Node>) -> HashMap<&'x str, usize> {
        let mut out = HashMap::new();
        for key in nodes.filter(|node| node.commutes).filter_map(|node| node.key.as_deref()) {
            *out.entry(key).or_default() += 1;
        }
        out
    }
    let before = [L, R].map(|v| count(rows[v].nodes.iter()));
    count(items.iter().filter_map(|item| item.node)).iter().any(|(key, now)| before.iter().all(|old| old.get(key).unwrap_or(&0) < now))
}

fn mentions(source: &str, name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    source.match_indices(name).any(|(at, _)| !source[..at].ends_with(word) && !source[at + name.len()..].starts_with(word))
}

fn first_now(items: &[Item]) -> bool {
    items.last().is_none_or(|item| item.node.is_some_and(|node| !node.named))
}

impl Merger<'_> {
    pub fn root(&self, sources: [&str; 3], nodes: [&Node; 3]) -> Out {
        let head = [B, L, R].map(|v| &sources[v][..nodes[v].range.start]);
        let tail = [B, L, R].map(|v| &sources[v][nodes[v].range.end..]);
        let mut out = Out::default();
        out.text(pick3(head[B], head[L], head[R]));
        out.append(self.pair(sources, nodes, false));
        out.text(pick3(tail[B], tail[L], tail[R]));
        out
    }

    fn copy(&self, source: &str, node: &Node) -> Out {
        let mut out = Out::default();
        out.shape.add(node);
        if !node.element {
            out.text(&source[node.range.clone()]);
            return out;
        }
        let end = node.core().range.end;
        out.text(&source[node.range.start..end]);
        out.pieces.push(self.sep(source, node));
        let tail = node.sep.as_ref().map_or(end, |sep| sep.end);
        out.text(source.get(tail..node.range.end).unwrap_or(""));
        out
    }

    fn sep(&self, source: &str, node: &Node) -> Piece {
        Piece::Sep(node.sep.as_ref().map(|sep| {
            let own = &source[sep.clone()];
            let spaced = source.get(node.core().range.end..sep.end).filter(|text| text.trim() == own);
            spaced.unwrap_or(own).to_owned()
        }))
    }

    /// `whole`: düğümün içi birleştirilmez, iki taraf da değiştirmişse çakışır.
    fn pair(&self, sources: [&str; 3], nodes: [&Node; 3], whole: bool) -> Out {
        let [b, l, r] = nodes;
        let kept = |v: usize| sources[v][nodes[v].range.clone()] == sources[B][b.range.clone()];
        if l.hash == r.hash {
            return if kept(L) { self.copy(sources[R], r) } else { self.copy(sources[L], l) };
        }
        let within =
            || if nodes.iter().any(|node| node.kind == UNIT) { Some(self.unit(sources, nodes)) } else { self.inner(sources, nodes) };
        // Bir taraf yalnızca biçimi değiştirmişse öbürünün değişikliği o biçime yerleşir.
        let still = [L, R].into_iter().find(|&v| nodes[v].hash == b.hash);
        let inside = if whole || still.is_some_and(kept) { None } else { within() };
        let mut out = inside.unwrap_or_else(|| match still {
            Some(v) => self.copy(sources[L + R - v], nodes[L + R - v]),
            None => self.lines(sources, nodes.map(|node| node.range.clone())),
        });
        if l.element && !out.has_sep() {
            out.pieces.push(self.sep(sources[L], l));
        }
        out
    }

    fn lines(&self, sources: [&str; 3], ranges: [Range<usize>; 3]) -> Out {
        let [b, l, r] = [B, L, R].map(|v| &sources[v][ranges[v].clone()]);
        // Taban sol sürümden türetildiyse metni yoktur.
        by_lines(if std::ptr::eq(sources[B], sources[L]) { "" } else { b }, l, r, self.whole)
    }

    /// Yorumlar ayrı, asıl düğüm ayrı birleşir.
    fn unit(&self, sources: [&str; 3], nodes: [&Node; 3]) -> Out {
        let rows = [B, L, R].map(|v| Row::of(sources[v], nodes[v], nodes[v].parts()));
        let main = nodes.map(|node| node.parts().iter().position(|part| std::ptr::eq(part, node.core())).unwrap_or(0));
        let count = rows[B].nodes.len();
        let maps = [L, R].map(|v| {
            let found = align(rows[B].nodes, rows[v].nodes);
            if found.to[main[B]] == Some(main[v]) && !found.moved {
                return found;
            }
            let to = (0..count).map(|at| (at == main[B]).then_some(main[v])).collect();
            Match { to, replaced: vec![false; count], moved: false }
        });
        let mut out = Out::default();
        for item in self.weave(rows, &maps) {
            let core = item.node.is_some_and(|node| std::ptr::eq(node, nodes[L].core()));
            out.text(item.gap);
            out.append(item.out);
            if core && nodes[L].element && !out.has_sep() {
                out.pieces.push(self.sep(sources[L], nodes[L]));
            }
        }
        out
    }

    fn inner(&self, sources: [&str; 3], nodes: [&Node; 3]) -> Option<Out> {
        if nodes.iter().any(|node| node.children.is_empty() || node.kind != nodes[B].kind) {
            return None;
        }
        if misfit(nodes) || numbers(sources, nodes) {
            return None;
        }
        let rows = [B, L, R].map(|v| Row::of(sources[v], nodes[v], &nodes[v].children));
        let maps = [L, R].map(|v| align(rows[B].nodes, rows[v].nodes));
        let items = match (maps[0].moved, maps[1].moved) {
            (false, false) => self.weave(rows, &maps),
            (true, true) => return None,
            (moved, _) => self.reorder(rows, &maps, if moved { L } else { R })?,
        };
        (!doubled(&items, &rows)).then(|| self.finish(items, rows, nodes[L].kind))
    }

    /// İki tarafta da duran düğümler yerinde kalır, aralarındaki bölümler ayrı ayrı birleşir.
    fn weave<'x>(&self, rows: [Row<'x>; 3], maps: Maps) -> Vec<Item<'x>> {
        let mut items = Vec::new();
        let mut from = [0; 3];
        for at in 0..=rows[B].nodes.len() {
            let anchor = maps[0].to.get(at).copied().flatten().zip(maps[1].to.get(at).copied().flatten());
            if anchor.is_none() && at < rows[B].nodes.len() {
                continue;
            }
            let to = anchor.map_or(rows.map(|row| row.nodes.len()), |(j, k)| [at, j, k]);
            self.section(&rows, [B, L, R].map(|v| from[v]..to[v]), maps, &mut items);
            if anchor.is_some() {
                let gap = self.between(&rows, to, first_now(&items)).to_owned();
                items.push(Item { gap, ..self.anchor(&rows, maps, to) });
                from = to.map(|at| at + 1);
            }
        }
        items
    }

    /// Üç sürümde de duran düğümün önündeki boşluk. Listenin başına geçen ya da baştan inen düğümünki örnek alınmaz.
    fn between<'x>(&self, rows: &[Row<'x>; 3], at: [usize; 3], first: bool) -> &'x str {
        let fits = |v: usize| rows[v].first(at[v]) == first;
        let gap = |v: usize| rows[v].gap(at[v]);
        match (fits(L), fits(R)) {
            (true, true) if fits(B) => pick3(gap(B), gap(L), gap(R)),
            (true, _) => gap(L),
            (_, true) => gap(R),
            _ => rows[L].placed(at[L], first, |_| false),
        }
    }

    fn anchor<'x>(&self, rows: &[Row<'x>; 3], maps: Maps, at: [usize; 3]) -> Item<'x> {
        let whole = maps.iter().any(|map| map.replaced[at[B]]);
        let out = self.pair(rows.map(|row| row.source), [B, L, R].map(|v| &rows[v].nodes[at[v]]), whole);
        Item { gap: rows[L].gap(at[L]).to_owned(), out, node: Some(&rows[L].nodes[at[L]]) }
    }

    fn place<'x>(&self, row: &Row<'x>, at: usize, first: bool, gone: impl Fn(usize) -> bool) -> Item<'x> {
        Item { gap: row.placed(at, first, gone).to_owned(), out: self.copy(row.source, &row.nodes[at]), node: Some(&row.nodes[at]) }
    }

    fn section<'x>(&self, rows: &[Row<'x>; 3], spans: [Range<usize>; 3], maps: Maps, items: &mut Vec<Item<'x>>) {
        let [b, l, r] = [B, L, R].map(|v| &rows[v].nodes[spans[v].clone()]);
        let side = if same(l, b) {
            Some(R)
        } else if same(r, b) || same(l, r) {
            Some(L)
        } else {
            None
        };
        if let Some(side) = side {
            for at in spans[side].clone() {
                items.push(self.place(&rows[side], at, first_now(items), |_| false));
            }
        } else if let Some(fresh) = self.mingle(rows, &spans, maps, first_now(items)) {
            items.extend(fresh);
        } else {
            let out = self.lines(rows.map(|row| row.source), [B, L, R].map(|v| rows[v].section(&spans[v])));
            items.push(Item { gap: String::new(), out, node: None });
        }
    }

    /// İki tarafın aynı yere eklediği, sırası önemsiz düğümleri yan yana koyar.
    fn mingle<'x>(&self, rows: &[Row<'x>; 3], spans: &[Range<usize>; 3], maps: Maps, first: bool) -> Option<Vec<Item<'x>>> {
        for at in spans[B].clone() {
            let old = &rows[B].nodes[at];
            // Bir taraf silmiş, öbürü ya bırakmış ya değiştirmiş.
            let changed = [L, R].iter().any(|&v| maps[v - 1].to[at].is_some_and(|now| rows[v].nodes[now].hash != old.hash));
            if changed || !old.commutes {
                return None;
            }
        }
        let gone = [L, R].map(|v| spans[B].clone().filter_map(|at| maps[v - 1].to[at]).collect::<Vec<usize>>());
        let fresh =
            [L, R].map(|v| spans[v].clone().filter(|at| !gone[v - 1].contains(at)).map(|at| (at, &rows[v].nodes[at])).collect::<Vec<_>>());
        // Aynı adı iki kez ekleyen tarafta hangisinin öbürüne karşılık geldiği belirsizdir.
        let once = fresh
            .iter()
            .all(|side| side.iter().enumerate().all(|(at, (_, node))| side[..at].iter().all(|(_, other)| other.key != node.key)));
        if !once || !fresh.iter().flatten().all(|(_, node)| node.commutes) || !self.independent(rows, &fresh) {
            return None;
        }
        let mut twins = Vec::new();
        let mut items: Vec<Item> = Vec::new();
        for &(at, node) in &fresh[0] {
            let first = first && items.is_empty();
            let twin = fresh[1].iter().find(|(_, other)| other.key == node.key);
            let Some(&(k, other)) = twin else {
                items.push(self.place(&rows[L], at, first, |k| gone[0].contains(&k)));
                continue;
            };
            twins.push(k);
            let base = common(node, other)?;
            let out = self.pair([rows[L].source, rows[L].source, rows[R].source], [&base, node, other], false);
            items.push(Item { gap: rows[L].placed(at, first, |k| gone[0].contains(&k)).to_owned(), out, node: Some(node) });
        }
        for &(at, _) in fresh[1].iter().filter(|(at, _)| !twins.contains(at)) {
            let first = first && items.is_empty();
            items.push(self.place(&rows[R], at, first, |k| gone[1].contains(&k)));
        }
        Some(items)
    }

    /// Bir tarafın atadığı ad öbür tarafın eklediğinde geçiyorsa sıra önemlidir.
    fn independent(&self, rows: &[Row; 3], fresh: &[Vec<(usize, &Node)>; 2]) -> bool {
        [(0, 1), (1, 0)].iter().all(|&(a, b)| {
            fresh[a].iter().filter(|(_, node)| node.assigns).all(|(_, node)| {
                let name = node.key.as_deref().and_then(|key| key.split(' ').next_back()).unwrap_or("");
                let others = fresh[b].iter().filter(|(_, other)| other.key != node.key);
                !others.clone().any(|(_, other)| mentions(&rows[b + 1].source[other.range.clone()], name))
            })
        })
    }

    /// Bir taraf bildirimlerin yerini değiştirmişse onun sırası kalır, öbür tarafın ekledikleri araya girer.
    fn reorder<'x>(&self, rows: [Row<'x>; 3], maps: Maps, side: usize) -> Option<Vec<Item<'x>>> {
        let other = L + R - side;
        let back = [L, R].map(|v| {
            let mut back = vec![None; rows[v].nodes.len()];
            maps[v - 1].to.iter().enumerate().for_each(|(at, to)| {
                if let Some(to) = to {
                    back[*to] = Some(at);
                }
            });
            back
        });
        for (at, old) in rows[B].nodes.iter().enumerate() {
            let changed = |v: usize| maps[v - 1].to[at].is_some_and(|now| rows[v].nodes[now].hash != old.hash);
            if maps[0].to[at].is_some() != maps[1].to[at].is_some() && (changed(L) || changed(R)) {
                return None;
            }
        }
        let mut items: Vec<Item> = Vec::new();
        let mut spot = vec![None; rows[other].nodes.len()];
        for at in 0..rows[side].nodes.len() {
            let Some(old) = back[side - 1][at] else {
                let gone = |k: usize| back[side - 1][k].is_some_and(|old| maps[other - 1].to[old].is_none());
                items.push(self.place(&rows[side], at, first_now(&items), gone));
                continue;
            };
            let Some(now) = maps[other - 1].to[old] else { continue };
            spot[now] = Some(items.len());
            let place = if side == L { [old, at, now] } else { [old, now, at] };
            items.push(Item { gap: rows[side].gap(at).to_owned(), ..self.anchor(&rows, maps, place) });
        }
        for at in 0..rows[other].nodes.len() {
            if back[other - 1][at].is_some() {
                continue;
            }
            if !rows[other].nodes[at].commutes {
                return None;
            }
            let to = spot[..at].iter().rev().flatten().next().map_or(0, |to| to + 1);
            let gone = |k: usize| spot[k].is_none();
            items.insert(to, self.place(&rows[other], at, first_now(&items[..to]), gone));
            spot.iter_mut().flatten().filter(|place| **place >= to).for_each(|place| *place += 1);
            spot[at] = Some(to);
        }
        Some(items)
    }

    /// Ayırıcıları yerleştirir.
    fn finish(&self, items: Vec<Item>, rows: [Row; 3], kind: &'static str) -> Out {
        let mut out = Out::default();
        let List { separator, .. } = self.lang.list(kind).unwrap_or(List { after: "", separator: "" });
        let last = items.iter().rposition(|item| item.node.is_none_or(|node| node.element));
        let [b, l, r] = rows.map(|row| row.nodes.iter().rfind(|node| node.element).map(|node| node.sep.is_some()));
        let trail = pick3(b, l, r).or(l).or(r).unwrap_or(false);
        // `;` satır sonunda atlanabilir, aynı türden komşular nasıl yazıldıysa öyle kalır.
        let written = |kind| rows.iter().flat_map(|row| row.nodes).any(|node| node.sep.is_some() && node.core().kind == kind);
        out.shape.tree.push(frame(kind));
        // Sondaki çakışmanın bir tarafı boş kalıyorsa önündeki öğenin ayırıcısı da çakışmaya girer.
        let open = last.and_then(|last| {
            items[last]
                .node
                .is_none()
                .then(|| [Side::Left, Side::Right].map(|side| !choose(&items[last].out.pieces, side).trim().is_empty()))
        });
        for (at, item) in items.into_iter().enumerate() {
            out.text(item.gap);
            let strict = separator == "," || item.node.is_some_and(|node| written(node.core().kind));
            out.shape.append(item.out.shape);
            out.loose |= item.out.loose;
            for piece in item.out.pieces {
                let Piece::Sep(own) = piece else {
                    out.pieces.push(piece);
                    continue;
                };
                let text = |needed: bool| {
                    if needed || separator != "," {
                        own.clone().unwrap_or(if needed { separator.to_owned() } else { String::new() })
                    } else {
                        String::new()
                    }
                };
                match open.filter(|_| Some(at + 1) == last) {
                    Some([left, right]) if left != right => {
                        let [left, right] = [left, right].map(|followed| text(if followed { strict } else { trail }));
                        out.pieces.push(Piece::Conflict(Conflict { base: left.clone(), left, right }));
                    }
                    _ => out.text(text(if Some(at) == last { trail } else { strict })),
                }
            }
        }
        out.shape.tree.push(0);
        let end = rows.map(|row| row.gap(row.nodes.len()));
        out.text(pick3(end[B], end[L], end[R]));
        out
    }
}
