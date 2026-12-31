//! Sayfanın çağırdığı yüz.
//!
//! Sayfa `girdi(boy)` ile yer ister, metinleri `\0` ile ayırıp yazar ve bir işlev çağırır. Sonuç `cikti()` adresinde
//! `cikti_boyu()` baytlık JSON'dur. Ayrıştırma sayfada, web-tree-sitter ile yapılır: `ayristir` metni alır, ağacı
//! yine `girdi` ile ayrılan yere yazar.

use std::cell::RefCell;

use kaynak_cekirdek::lang::Lang;
use kaynak_cekirdek::render::{Piece, Side, choose};
use kaynak_cekirdek::tree::{Raw, intern};
use kaynak_cekirdek::{How, by_lines, lines, merge};
use serde_json::{Value, json};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static KINDS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static FIELDS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

#[link(wasm_import_module = "sayfa")]
unsafe extern "C" {
    /// Ağacı `girdi`ye yazar. Sözdizimi bozuksa 0 döner.
    safe fn ayristir(text: *const u8, length: usize) -> u32;
}

#[unsafe(no_mangle)]
extern "C" fn girdi(length: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
extern "C" fn cikti() -> *const u8 {
    OUTPUT.with_borrow(|output| output.as_ptr())
}

#[unsafe(no_mangle)]
extern "C" fn cikti_boyu() -> usize {
    OUTPUT.with_borrow(Vec::len)
}

fn texts() -> Vec<String> {
    let input = INPUT.take();
    String::from_utf8_lossy(&input).split('\0').map(str::to_owned).collect()
}

/// Dilbilgisinin düğüm türleri, numara sırasıyla.
#[unsafe(no_mangle)]
extern "C" fn turler() {
    KINDS.set(texts().iter().map(|name| intern(name)).collect());
}

/// Alan adları. İlki boştur.
#[unsafe(no_mangle)]
extern "C" fn alanlar() {
    FIELDS.set(texts().iter().map(|name| intern(name)).collect());
}

/// Dil, ortak ata, bizim, onların.
#[unsafe(no_mangle)]
extern "C" fn birlestir() {
    let texts = texts();
    let value = match &texts[..] {
        [lang, base, left, right] => Lang::by_name(lang).map(|lang| answer(lang, base, left, right)),
        _ => None,
    };
    OUTPUT.set(value.unwrap_or(Value::Null).to_string().into_bytes());
}

fn answer(lang: &Lang, base: &str, left: &str, right: &str) -> Value {
    let merged = merge(lang, &parse, base, left, right, false);
    let paint = Paint { base, left, right };
    json!({
        "satir": paint.pieces(&by_lines(base, left, right)),
        "agac": paint.pieces(&merged.pieces),
        "yol": if merged.how == How::Tree { "agac" } else { "satir" },
        "neden": merged.reason.map(|reason| format!("{reason:?}")),
        "sol": paint.changes(left, 1),
        "sag": paint.changes(right, 2),
    })
}

fn parse(text: &str) -> Option<Raw> {
    if ayristir(text.as_ptr(), text.len()) == 0 {
        return None;
    }
    // Sayfa konumları UTF-16 birimiyle sayar.
    let mut places = Vec::with_capacity(text.len() + 1);
    for (at, c) in text.char_indices() {
        places.extend(std::iter::repeat_n(at, c.len_utf16()));
    }
    places.push(text.len());
    let input = INPUT.take();
    let mut numbers = input.as_chunks::<4>().0.iter().map(|four| u32::from_le_bytes(*four) as usize);
    KINDS.with_borrow(|kinds| FIELDS.with_borrow(|fields| read(&mut numbers, &places, kinds, fields)))
}

fn read(numbers: &mut impl Iterator<Item = usize>, places: &[usize], kinds: &[&'static str], fields: &[&'static str]) -> Option<Raw> {
    let mut next = || numbers.next();
    let (kind, field, start, end, flags, count) = (next()?, next()?, next()?, next()?, next()?, next()?);
    let children = (0..count).map(|_| read(numbers, places, kinds, fields)).collect::<Option<_>>()?;
    Some(Raw {
        // Sayfanın listesinde olmayan tek tür `ERROR`dur, o da buraya gelmez.
        kind: kinds.get(kind).copied().unwrap_or("ERROR"),
        field: fields.get(field).copied().filter(|name| !name.is_empty()),
        range: *places.get(start)?..*places.get(end)?,
        named: flags & 1 != 0,
        extra: flags & 2 != 0,
        children,
    })
}

fn words(text: &str) -> Vec<&str> {
    let class = |c: char| {
        if c.is_alphanumeric() || c == '_' {
            0
        } else if c.is_whitespace() {
            1
        } else {
            2
        }
    };
    let mut out = Vec::new();
    let mut from = 0;
    let mut last = 2;
    for (at, c) in text.char_indices() {
        if at > from && (class(c) != last || last == 2 || c == '\n') {
            out.push(&text[from..at]);
            from = at;
        }
        // Satır sonu tek başına durur, satır satır bölününce de aynı sözcükler çıkar.
        last = if c == '\n' { 2 } else { class(c) };
    }
    if from < text.len() {
        out.push(&text[from..]);
    }
    out
}

/// `own`un hangi sözcükleri `other`da da var. Önce satırlar, sonra değişen satırların sözcükleri eşlenir.
fn known(own: &str, other: &str) -> Vec<bool> {
    let [ours, theirs]: [Vec<&str>; 2] = [own, other].map(|text| text.split_inclusive('\n').collect());
    let mut to = lines::matches(&ours, &theirs);
    // Eklenen işlevin kapanış parantezi kendisinin sayılsın, bir öncekinin değil.
    for (from, end) in added(&to) {
        let (mut from, mut end) = (from, end);
        while end < to.len() && to[end].is_some() && ours[from] == ours[end] {
            to.swap(from, end);
            (from, end) = (from + 1, end + 1);
        }
    }

    let mut out = Vec::new();
    let (mut at, mut next) = (0, 0);
    while at < ours.len() {
        if let Some(found) = to[at] {
            out.extend(words(ours[at]).iter().map(|_| true));
            (at, next) = (at + 1, found + 1);
            continue;
        }
        let end = (at..ours.len()).find(|&i| to[i].is_some()).unwrap_or(ours.len());
        let stop = to.get(end).copied().flatten().unwrap_or(theirs.len());
        out.extend(changed(&ours[at..end].concat(), &theirs[next..stop].concat()));
        (at, next) = (end, stop);
    }
    out
}

fn changed(own: &str, other: &str) -> Vec<bool> {
    let (own, other) = (words(own), words(other));
    let mut to = lines::matches(&own, &other);
    let size =
        |keep: &dyn Fn(usize) -> bool| own.iter().enumerate().filter(|(at, _)| keep(*at)).map(|(_, word)| word.trim().len()).sum::<usize>();
    // Birkaç noktalama işaretinin tutması satırı aynı satır yapmaz.
    if size(&|at| to[at].is_some()) * 3 < size(&|_| true) {
        return vec![false; own.len()];
    }
    // `a, b`ye eklenen `, c`de virgül `c`nindir.
    for (from, end) in added(&to) {
        let (mut from, mut end) = (from, end);
        while from > 0 && to[from - 1].is_some() && own[from - 1] == own[end - 1] {
            to.swap(from - 1, end - 1);
            (from, end) = (from - 1, end - 1);
        }
    }
    to.iter().map(Option::is_some).collect()
}

/// Karşılığında bir şey silinmemiş ekler.
fn added(to: &[Option<usize>]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut at, mut next) = (0, 0);
    while at < to.len() {
        if let Some(found) = to[at] {
            (at, next) = (at + 1, found + 1);
            continue;
        }
        let end = (at..to.len()).find(|&i| to[i].is_some()).unwrap_or(to.len());
        if to.get(end).copied().flatten().is_none_or(|found| found == next) {
            out.push((at, end));
        }
        at = end;
    }
    out
}

/// Hangi sözcük hangi taraftan geldi: 0 ortak atada da var, 1 bizim, 2 onların, 3 ikisinin.
struct Paint<'a> {
    base: &'a str,
    left: &'a str,
    right: &'a str,
}

impl Paint<'_> {
    fn pieces(&self, pieces: &[Piece]) -> Value {
        let text = |piece: &Piece| choose(std::slice::from_ref(piece), Side::Left);
        let whole: String = pieces.iter().filter(|piece| !matches!(piece, Piece::Conflict(_))).map(text).collect();
        let mut spans = self.spans(&whole).into_iter();
        let mut rest: Option<(u8, String)> = None;
        let mut out = Vec::new();
        for piece in pieces {
            if let Piece::Conflict(conflict) = piece {
                out.push(json!({ "sol": conflict.left, "sag": conflict.right }));
                continue;
            }
            let mut need = text(piece).len();
            while need > 0 {
                let Some((side, mut span)) = rest.take().or_else(|| spans.next()) else { break };
                if span.len() > need {
                    rest = Some((side, span.split_off(need)));
                }
                need -= span.len();
                out.push(json!([side, span]));
            }
        }
        out.into()
    }

    fn changes(&self, text: &str, side: u8) -> Vec<(u8, String)> {
        gather(words(text).into_iter().zip(known(text, self.base)).map(|(word, old)| (if old { 0 } else { side }, word)))
    }

    fn spans(&self, text: &str) -> Vec<(u8, String)> {
        let [base, left, right] = [self.base, self.left, self.right].map(|other| known(text, other));
        let side = |at: usize| match (base[at], left[at], right[at]) {
            (true, ..) | (_, false, false) => 0,
            (_, true, true) => 3,
            (_, true, _) => 1,
            _ => 2,
        };
        gather(words(text).into_iter().enumerate().map(|(at, word)| (side(at), word)))
    }
}

/// Yan yana duran aynı renkleri birleştirir.
fn gather<'a>(words: impl Iterator<Item = (u8, &'a str)>) -> Vec<(u8, String)> {
    let mut out: Vec<(u8, String)> = Vec::new();
    for (side, word) in words {
        match out.last_mut() {
            Some((last, text)) if *last == side => text.push_str(word),
            _ => out.push((side, word.to_owned())),
        }
    }
    out
}
