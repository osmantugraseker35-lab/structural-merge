//! Üç sürümü sözdizimi ağacına bakarak birleştirir.

pub mod align;
pub mod lang;
pub mod lines;
mod merge;
#[cfg(feature = "ayristir")]
pub mod parse;
pub mod render;
pub mod tree;

use std::collections::HashMap;

use lang::Lang;
use lines::Hunk;
use render::{Conflict, Piece, Side, choose, settle};
use tree::{Node, Raw, Shape, UNIT, build, digest};

/// Metni ağaca çevirir, sözdizimi bozuksa vermez.
pub type Parse<'p> = &'p dyn Fn(&str) -> Option<Raw>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum How {
    /// Git'in yaptığı gibi.
    Lines,
    Tree,
}

/// Ağaçla birleştirmenin neden kullanılmadığı.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reason {
    /// Satır satır çakışmadan birleşti.
    Clean,
    /// Sürümlerden birinin sözdizimi bozuk.
    Syntax,
    /// Sonuç yeniden okununca beklenen ağaç çıkmadı.
    Check,
    /// Ağaçla kalan çakışma daha büyük.
    Larger,
}

#[derive(Debug)]
pub struct Merged {
    pub pieces: Vec<Piece>,
    pub how: How,
    pub reason: Option<Reason>,
}

impl Merged {
    pub fn conflicts(&self) -> impl Iterator<Item = &Conflict> {
        self.pieces.iter().filter_map(|piece| match piece {
            Piece::Conflict(conflict) => Some(conflict),
            _ => None,
        })
    }

    pub fn is_clean(&self) -> bool {
        self.conflicts().next().is_none()
    }
}

fn size(pieces: &[Piece]) -> usize {
    pieces.iter().map(|piece| if let Piece::Conflict(conflict) = piece { conflict.lines() } else { 0 }).sum()
}

pub fn by_lines(base: &str, left: &str, right: &str) -> Vec<Piece> {
    let pieces = lines::merge(base, left, right).into_iter().map(|hunk| match hunk {
        Hunk::Same(lines) => Piece::Text(lines.concat()),
        Hunk::Conflict { base, left, right } => {
            Piece::Conflict(Conflict { base: base.concat(), left: left.concat(), right: right.concat() })
        }
    });
    settle(pieces.collect())
}

/// Satır satır sonuç çakışmasızsa (`always` değilse) onu verir. Değilse ağaca geçer, daha büyük çakışma bırakmaz.
pub fn merge(lang: &Lang, parse: Parse, base: &str, left: &str, right: &str, always: bool) -> Merged {
    improve(lang, parse, [base, left, right], by_lines(base, left, right), always)
}

/// Git'in bıraktığı sonuçtan başlar.
pub fn improve(lang: &Lang, parse: Parse, sources: [&str; 3], plain: Vec<Piece>, always: bool) -> Merged {
    let clean = size(&plain) == 0;
    if clean && !always {
        return Merged { pieces: plain, how: How::Lines, reason: Some(Reason::Clean) };
    }
    let crlf = sources[1].contains("\r\n");
    let unix = sources.map(|text| text.replace("\r\n", "\n"));
    let reason = match by_tree(lang, parse, unix.each_ref().map(|text| text.as_str())) {
        Ok(pieces) if clean || size(&pieces) <= size(&plain) => {
            let mut merged = Merged { pieces, how: How::Tree, reason: None };
            if crlf {
                merged.pieces.iter_mut().for_each(restore);
            }
            return merged;
        }
        Ok(_) => Reason::Larger,
        Err(reason) => reason,
    };
    Merged { pieces: plain, how: How::Lines, reason: Some(reason) }
}

fn restore(piece: &mut Piece) {
    let fix = |text: &mut String| *text = text.replace('\n', "\r\n");
    match piece {
        Piece::Text(text) => fix(text),
        Piece::Sep(own) => own.iter_mut().for_each(fix),
        Piece::Conflict(Conflict { base, left, right }) => [base, left, right].into_iter().for_each(fix),
    }
}

/// Bildirimlerin adları, içinde durdukları bildirimle birlikte.
fn names(node: &Node, path: u64, out: &mut HashMap<u64, u32>) {
    let mut path = path;
    if let Some(key) = &node.key
        && node.kind != UNIT
    {
        path = digest((path, key));
        if node.commutes && !node.assigns {
            *out.entry(path).or_default() += 1;
        }
        if node.by_text {
            return;
        }
    }
    node.children.iter().for_each(|child| names(child, path, out));
}

pub fn by_tree(lang: &Lang, parse: Parse, sources: [&str; 3]) -> Result<Vec<Piece>, Reason> {
    let read = |text: &str| parse(text).map(|raw| build(&raw, text, lang));
    let nodes: Vec<Node> = sources.iter().map(|text| read(text)).collect::<Option<_>>().ok_or(Reason::Syntax)?;
    let counted = |node: &Node| {
        let mut out = HashMap::new();
        names(node, 0, &mut out);
        out
    };
    let before = [counted(&nodes[1]), counted(&nodes[2])];
    let attempt = |whole: bool| {
        let out = merge::Merger { lang, whole }.root(sources, [&nodes[0], &nodes[1], &nodes[2]]);
        let pieces = settle(out.pieces);
        let clean = size(&pieces) == 0;
        for side in [Side::Left, Side::Right] {
            let again = read(&choose(&pieces, side))?;
            // Aynı bildirim iki kez yazılmışsa taraflar onu ayrı yerlere eklemiştir.
            if counted(&again).iter().any(|(name, count)| *count > 1 && before.iter().all(|old| old.get(name).unwrap_or(&0) < count)) {
                return None;
            }
            if clean {
                let mut found = Shape::default();
                found.add(&again);
                return (out.loose || found == out.shape).then_some(pieces);
            }
        }
        Some(pieces)
    };
    attempt(false).or_else(|| attempt(true)).ok_or(Reason::Check)
}
