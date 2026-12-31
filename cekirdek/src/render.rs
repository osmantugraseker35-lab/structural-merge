#[derive(Debug, Clone, PartialEq)]
pub struct Conflict {
    pub base: String,
    pub left: String,
    pub right: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Text(String),
    /// Liste öğesinin ardındaki ayırıcı, varsa yazıldığı biçimiyle.
    Sep(Option<String>),
    Conflict(Conflict),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Left,
    Right,
}

impl Conflict {
    fn push(&mut self, text: &str) {
        [&mut self.base, &mut self.left, &mut self.right].into_iter().for_each(|side| side.push_str(text));
    }

    pub fn lines(&self) -> usize {
        self.left.lines().count() + self.right.lines().count()
    }
}

/// Çakışmaları tam satırlara genişletir, iki tarafta da aynı olan satırları dışarı çıkarır.
pub fn settle(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut open: Option<Conflict> = None;
    for piece in pieces {
        let more = match piece {
            Piece::Text(more) => more,
            Piece::Sep(own) => own.unwrap_or_default(),
            Piece::Conflict(found) => {
                let now = open.get_or_insert_with(|| {
                    let head = text.split_off(text.rfind('\n').map_or(0, |at| at + 1));
                    Conflict { base: head.clone(), left: head.clone(), right: head }
                });
                now.base.push_str(&found.base);
                now.left.push_str(&found.left);
                now.right.push_str(&found.right);
                continue;
            }
        };
        let Some(mut now) = open.take() else {
            text.push_str(&more);
            continue;
        };
        match more.find('\n') {
            None => {
                now.push(&more);
                open = Some(now);
            }
            Some(at) => {
                now.push(&more[..=at]);
                close(now, &mut text, &mut out);
                text.push_str(&more[at + 1..]);
            }
        }
    }
    if let Some(now) = open {
        close(now, &mut text, &mut out);
    }
    if !text.is_empty() {
        out.push(Piece::Text(text));
    }
    out
}

fn close(conflict: Conflict, text: &mut String, out: &mut Vec<Piece>) {
    let lines = |side: &str| side.split_inclusive('\n').map(str::to_owned).collect::<Vec<_>>();
    let (left, right, base) = (lines(&conflict.left), lines(&conflict.right), lines(&conflict.base));
    let head = left.iter().zip(&right).take_while(|(x, y)| x == y).count();
    let tail = left[head..].iter().rev().zip(right[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    text.push_str(&left[..head].concat());
    let rest = left[left.len() - tail..].concat();
    if head + tail < left.len().max(right.len()) {
        let above = base.iter().zip(&left[..head]).take_while(|(x, y)| x == y).count();
        let below = base[above..].iter().rev().zip(left[left.len() - tail..].iter().rev()).take_while(|(x, y)| x == y).count();
        if !text.is_empty() {
            out.push(Piece::Text(std::mem::take(text)));
        }
        out.push(Piece::Conflict(Conflict {
            base: base[above..base.len() - below].concat(),
            left: left[head..left.len() - tail].concat(),
            right: right[head..right.len() - tail].concat(),
        }));
    }
    text.push_str(&rest);
}

/// Her çakışmada bir tarafı seçerek metin kurar.
pub fn choose(pieces: &[Piece], side: Side) -> String {
    let one = |piece: &Piece| match piece {
        Piece::Text(text) => text.clone(),
        Piece::Sep(own) => own.clone().unwrap_or_default(),
        Piece::Conflict(conflict) if side == Side::Left => conflict.left.clone(),
        Piece::Conflict(conflict) => conflict.right.clone(),
    };
    pieces.iter().map(one).collect()
}

/// Çakışma işaretlerinin görünüşü.
#[derive(Debug, Clone)]
pub struct Markers {
    pub size: usize,
    pub left: String,
    pub right: String,
    /// Verilirse ortak atanın metni de yazılır.
    pub base: Option<String>,
}

/// Git'in çakışma işaretlerini okur, ortak ata bölümü olmayabilir.
pub fn read_markers(text: &str, size: usize) -> Vec<Piece> {
    let mut out = vec![Piece::Text(String::new())];
    let mut part = 0;
    let marks = ["<", "|", "=", ">"].map(|sign| sign.repeat(size));
    for line in text.split_inclusive('\n') {
        if part == 1 && line.starts_with(&marks[2]) {
            part = 3;
            continue;
        }
        if part < 4 && line.starts_with(&marks[part]) {
            part += 1;
            if part == 1 {
                out.push(Piece::Conflict(Conflict { base: String::new(), left: String::new(), right: String::new() }));
            } else if part == 4 {
                part = 0;
                out.push(Piece::Text(String::new()));
            }
            continue;
        }
        match out.last_mut() {
            Some(Piece::Text(text)) => text.push_str(line),
            Some(Piece::Conflict(conflict)) => [&mut conflict.left, &mut conflict.base, &mut conflict.right][part - 1].push_str(line),
            _ => {}
        }
    }
    out.retain(|piece| *piece != Piece::Text(String::new()));
    out
}

pub fn render(pieces: &[Piece], markers: &Markers) -> String {
    let mut out = String::new();
    let mark = |sign: &str, label: &str| format!("{} {label}", sign.repeat(markers.size)).trim_end().to_owned() + "\n";
    let side = |text: &str| if text.is_empty() || text.ends_with('\n') { text.to_owned() } else { format!("{text}\n") };
    for piece in pieces {
        match piece {
            Piece::Text(text) => out.push_str(text),
            Piece::Sep(own) => out.push_str(own.as_deref().unwrap_or("")),
            Piece::Conflict(conflict) => {
                out.push_str(&mark("<", &markers.left));
                out.push_str(&side(&conflict.left));
                if let Some(label) = &markers.base {
                    out.push_str(&mark("|", label));
                    out.push_str(&side(&conflict.base));
                }
                out.push_str(&mark("=", ""));
                out.push_str(&side(&conflict.right));
                out.push_str(&mark(">", &markers.right));
            }
        }
    }
    out
}
