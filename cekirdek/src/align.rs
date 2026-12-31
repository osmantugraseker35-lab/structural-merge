use std::collections::HashMap;
use std::hash::Hash;

use crate::tree::Node;

/// Bu büyüklükten sonra benzerlik aranmaz, yalnızca aynı olanlar eşlenir.
const CELLS: usize = 1_500_000;

/// `a`nın her düğümünün `b`deki karşılığı.
pub struct Match {
    pub to: Vec<Option<usize>>,
    /// Yerine bambaşka bir şey konmuş, içleri birbirine karıştırılmaz.
    pub replaced: Vec<bool>,
    /// Sırası değişmiş karşılık var.
    pub moved: bool,
}

fn score(a: &Node, b: &Node) -> u32 {
    if a.hash == b.hash {
        return 4 * a.size + 4;
    }
    let (x, y) = (a.core(), b.core());
    if x.kind != y.kind {
        return 0;
    }
    if a.key.is_some() && a.key == b.key {
        return 2 * a.size.max(b.size) + 2;
    }
    let likeness = x.similarity(y);
    let enough = if a.key.is_some() && b.key.is_some() { 0.7 } else { 0.5 };
    if likeness < enough { 0 } else { (likeness * a.size.min(b.size) as f32) as u32 + 1 }
}

pub fn align(a: &[Node], b: &[Node]) -> Match {
    let mut to = vec![None; a.len()];
    block(a, b, 0, 0, &mut to);

    // Türü listede tek olan düğüm, içi tümüyle değişse de aynı yerdedir (işlevin gövdesi gibi).
    let single = |list: &[Node], node: &Node| list.iter().filter(|other| other.core().kind == node.core().kind).count() == 1;
    let mut taken = vec![false; b.len()];
    to.iter().flatten().for_each(|&j: &usize| taken[j] = true);
    for i in 0..a.len() {
        if to[i].is_some() || !a[i].named {
            continue;
        }
        let low = to[..i].iter().rev().flatten().next().map_or(0, |j| j + 1);
        let high = to[i + 1..].iter().flatten().next().copied().unwrap_or(b.len());
        let fits = |j: usize| !taken[j] && b[j].core().kind == a[i].core().kind && !b[j].core().children.is_empty();
        let mut close = (low..high).filter(|&j| fits(j));
        let Some(first) = close.next() else { continue };
        let only = close.next().is_none();
        // Arada iki yanda da aynı sayıda düğüm varsa (art arda değişen adlar) sıradaki karşılığı bellidir.
        let start = to[..i].iter().rposition(Option::is_some).map_or(0, |k| k + 1);
        let end = to[i + 1..].iter().position(Option::is_some).map_or(a.len(), |k| i + 1 + k);
        let twin = Some(low + (i - start)).filter(|&j| end - start == high - low && fits(j));
        let j = twin.unwrap_or(first);
        let found = match (&a[i].key, &b[j].key) {
            (None, None) => single(a, &a[i]) && single(b, &b[j]),
            // Adı değişmiş bildirim: eski ad yenide, yeni ad eskide yoktur.
            (Some(old), Some(new)) => {
                let has = |list: &[Node], key: &String| list.iter().any(|node| node.key.as_ref() == Some(key));
                (only || twin.is_some()) && !has(b, old) && !has(a, new) && a[i].core().similarity(b[j].core()) >= 0.5
            }
            _ => false,
        };
        if found {
            to[i] = Some(j);
            taken[j] = true;
        }
    }

    let mut replaced = vec![false; a.len()];
    let (mut i, mut j) = (0, 0);
    for at in 0..=a.len() {
        let next = if at < a.len() { to[at] } else { Some(b.len()) };
        let Some(next) = next else { continue };
        if at - i == next - j && a[i..at].iter().zip(&b[j..next]).all(|(x, y)| swaps(x, y)) {
            for k in 0..at - i {
                to[i + k] = Some(j + k);
                replaced[i + k] = true;
                taken[j + k] = true;
            }
        }
        (i, j) = (at + 1, next + 1);
    }

    // Yeri değişen bildirimler adlarından bulunur.
    let mut names: HashMap<&str, Option<usize>> = HashMap::new();
    for (j, node) in b.iter().enumerate() {
        if let Some(key) = &node.key {
            names.entry(key).and_modify(|slot| *slot = None).or_insert((!taken[j] && node.commutes).then_some(j));
        }
    }
    let mut moved = false;
    for i in 0..a.len() {
        if to[i].is_some() || !a[i].commutes {
            continue;
        }
        let Some(key) = &a[i].key else { continue };
        let unique = a.iter().filter(|other| other.key.as_ref() == Some(key)).count() == 1;
        if let Some(Some(j)) = names.get(key.as_str()).copied().filter(|_| unique) {
            to[i] = Some(j);
            moved = true;
        }
    }
    Match { to, replaced, moved }
}

fn is_import(node: &Node) -> bool {
    matches!(node.core().kind, "import_specifier" | "export_specifier" | "dotted_name" | "aliased_import")
}

/// Aynı yerde duran iki öğe ya da iki yaprak birbirinin yerine geçmiştir.
fn swaps(a: &Node, b: &Node) -> bool {
    let leaf = |node: &Node| node.named && node.children.is_empty();
    a.element && b.element && !(is_import(a) && is_import(b))
        || a.key.is_none() && b.key.is_none() && leaf(a) && leaf(b) && a.kind == b.kind
}

/// İki tarafın ayrı ayrı eklediği aynı adlı düğümün ortak kısmı. Sırası önemli fazlalık varsa yoktur.
pub fn common(a: &Node, b: &Node) -> Option<Node> {
    if a.hash == b.hash {
        return Some(a.clone());
    }
    if a.kind != b.kind || a.children.is_empty() || b.children.is_empty() {
        return None;
    }
    let Match { mut to, replaced, .. } = align(&a.children, &b.children);
    to.iter_mut().zip(replaced).filter(|(_, replaced)| *replaced).for_each(|(to, _)| *to = None);
    let alone = b.children.iter().enumerate().filter(|(j, _)| !to.contains(&Some(*j))).map(|(_, node)| node);
    if !a.children.iter().zip(&to).filter(|(_, to)| to.is_none()).map(|(node, _)| node).chain(alone).all(|node| node.commutes) {
        return None;
    }
    let children =
        a.children.iter().zip(&to).filter_map(|(node, to)| to.map(|j| common(node, &b.children[j]))).collect::<Option<Vec<_>>>()?;
    Some(a.with_children(children))
}

fn block(a: &[Node], b: &[Node], i0: usize, j0: usize, to: &mut [Option<usize>]) {
    let head = a.iter().zip(b).take_while(|(x, y)| x.hash == y.hash).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x.hash == y.hash).count();
    for k in 0..head {
        to[i0 + k] = Some(j0 + k);
    }
    for k in 1..=tail {
        to[i0 + a.len() - k] = Some(j0 + b.len() - k);
    }
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let (i0, j0) = (i0 + head, j0 + head);
    if a.is_empty() || b.is_empty() {
        return;
    }
    if a.len() * b.len() <= CELLS {
        return table(a, b, i0, j0, to);
    }
    // Tablo çok büyük: iki tarafta da tek olan düğümlerden bölünür.
    let hashes = |nodes: &[Node]| nodes.iter().map(|node| node.hash).collect::<Vec<_>>();
    let chain = rising(&unique_pairs(&hashes(a), &hashes(b)));
    if chain.is_empty() {
        return;
    }
    let (mut i, mut j) = (0, 0);
    for &(x, y) in &chain {
        block(&a[i..x], &b[j..y], i0 + i, j0 + j, to);
        to[i0 + x] = Some(j0 + y);
        (i, j) = (x + 1, y + 1);
    }
    block(&a[i..], &b[j..], i0 + i, j0 + j, to);
}

/// İki listede de tam bir kez geçenlerin yerleri.
pub fn unique_pairs<T: Eq + Hash + Copy>(a: &[T], b: &[T]) -> Vec<(usize, usize)> {
    let mut count: HashMap<T, (usize, usize, usize)> = HashMap::new();
    a.iter().for_each(|item| count.entry(*item).or_default().0 += 1);
    for (j, item) in b.iter().enumerate() {
        let slot = count.entry(*item).or_default();
        (slot.1, slot.2) = (slot.1 + 1, j);
    }
    let once = |(i, item): (usize, &T)| count.get(item).filter(|slot| (slot.0, slot.1) == (1, 1)).map(|slot| (i, slot.2));
    a.iter().enumerate().filter_map(once).collect()
}

/// İki sırayı da bozmayan en uzun dizi.
pub fn rising(pairs: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut ends: Vec<usize> = Vec::new();
    let mut before = vec![None; pairs.len()];
    for (k, &(_, y)) in pairs.iter().enumerate() {
        let at = ends.partition_point(|&end| pairs[end].1 < y);
        before[k] = at.checked_sub(1).map(|prev| ends[prev]);
        if at == ends.len() { ends.push(k) } else { ends[at] = k }
    }
    let mut out: Vec<_> = std::iter::successors(ends.last().copied(), |&k| before[k]).map(|k| pairs[k]).collect();
    out.reverse();
    out
}

fn table(a: &[Node], b: &[Node], i0: usize, j0: usize, to: &mut [Option<usize>]) {
    let width = b.len() + 1;
    let mut best = vec![0u32; (a.len() + 1) * width];
    let mut pair = vec![0u32; a.len() * b.len()];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            let match_score = score(&a[i], &b[j]);
            pair[i * b.len() + j] = match_score;
            let skip = best[(i + 1) * width + j].max(best[i * width + j + 1]);
            best[i * width + j] = if match_score > 0 { skip.max(match_score + best[(i + 1) * width + j + 1]) } else { skip };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let now = best[i * width + j];
        let own = pair[i * b.len() + j];
        if own > 0 && now == own + best[(i + 1) * width + j + 1] {
            to[i0 + i] = Some(j0 + j);
            (i, j) = (i + 1, j + 1);
        } else if now == best[(i + 1) * width + j] {
            i += 1;
        } else {
            j += 1;
        }
    }
}
