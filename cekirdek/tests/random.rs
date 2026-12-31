//! Gerçek dosyalarda rastgele değişiklik yapılır, birleştirme yapılan değişikliklerden tek tek denetlenir.

use kaynak_cekirdek::lang::Lang;
use kaynak_cekirdek::parse::parse;
use kaynak_cekirdek::render::{Side, choose};
use kaynak_cekirdek::tree::{Raw, Shape, build};
use kaynak_cekirdek::{How, merge};

struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

const FILES: &[(&str, &str)] = &[
    ("a.js", include_str!("dosyalar/kuyruk.js")),
    ("a.ts", include_str!("dosyalar/sepet.ts")),
    ("a.py", include_str!("dosyalar/rapor.py")),
    ("a.rs", include_str!("dosyalar/zamanlayici.rs")),
    ("a.java", include_str!("dosyalar/Hesap.java")),
    ("a.go", include_str!("dosyalar/sunucu.go")),
    ("a.cs", include_str!("dosyalar/Stok.cs")),
    ("a.json", include_str!("dosyalar/ayar.json")),
];

/// `ad: değer` ikilisinin adı değişmişse başka bir öğedir, değerini öbür taraf değiştirdiğinde çakışması doğrudur.
const PAIRS: &[&str] = &["pair", "keyword_argument", "keyed_element", "field_initializer", "enum_assignment", "assignment_expression"];

/// Sözcükler ve içinde durdukları ikilinin yeri.
fn words<'r>(raw: &'r Raw, group: usize, out: &mut Vec<(&'r Raw, usize)>) {
    if raw.children.is_empty() && raw.named && !raw.extra && !raw.range.is_empty() {
        out.push((raw, if group > 0 { group } else { raw.range.start }));
    }
    let group = if group == 0 && PAIRS.contains(&raw.kind) { raw.range.start } else { group };
    raw.children.iter().for_each(|child| words(child, group, out));
}

/// Adların sonuna ek koyar. Yerleri ayrı olan iki değişiklik her zaman birleşebilmelidir.
fn rename(source: &str, places: &[(usize, String)]) -> String {
    let mut out = source.to_owned();
    let mut places = places.to_vec();
    places.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    places.iter().for_each(|(at, text)| out.insert_str(*at, text));
    out
}

fn shape(lang: &Lang, text: &str) -> Shape {
    let raw = parse(lang, text).unwrap_or_else(|| panic!("sözdizimi bozuk:\n{text}"));
    let mut out = Shape::default();
    out.add(&build(&raw, text, lang));
    out
}

fn seeds() -> impl Iterator<Item = u64> {
    let from: u64 = std::env::var("TOHUM_BASI").ok().and_then(|text| text.parse().ok()).unwrap_or(0);
    let count: u64 = std::env::var("TOHUM_SAYISI").ok().and_then(|text| text.parse().ok()).unwrap_or(150);
    // 80120: Python'da art arda iki alanın adı değişirken birinin türü de değişiyordu.
    (from..from + count).chain([80_120])
}

fn sorted(line: &str) -> Vec<char> {
    let mut out: Vec<char> = line.chars().collect();
    out.sort_unstable();
    out
}

/// Bir satırda bile olsa ayrı sözcüklere dokunan iki taraf tam olarak birleşir.
#[test]
fn separate_words_always_merge() {
    for (path, source) in FILES {
        let lang = Lang::for_path(path).unwrap();
        let raw = parse(lang, source).unwrap();
        let mut found = Vec::new();
        words(&raw, 0, &mut found);
        found.retain(|(word, _)| word.kind.contains("identifier") || word.kind == "number" || word.kind == "integer");
        let place = |word: &Raw| (word.range.end, if word.kind.contains("identifier") { "Yeni".to_owned() } else { "7".to_owned() });
        // Go'da `make([]int, 0)` ancak adı `make` ise geçerlidir.
        found.retain(|(word, _)| parse(lang, &rename(source, &[place(word)])).is_some());
        for seed in seeds() {
            let mut dice = Dice(seed);
            let mut sides: [Vec<(usize, String)>; 2] = Default::default();
            let mut owner = std::collections::HashMap::new();
            for _ in 0..1 + dice.below(8) {
                let (word, group) = found[dice.below(found.len())];
                let place = place(word);
                if !sides.iter().flatten().any(|(at, _)| *at == place.0) {
                    let side = *owner.entry(group).or_insert_with(|| dice.below(2));
                    sides[side].push(place);
                }
            }
            let [left, right] = [0, 1].map(|side| rename(source, &sides[side]));
            let both = rename(source, &sides.concat());
            let merged = merge(lang, &|text| parse(lang, text), source, &left, &right, true);
            assert!(merged.is_clean(), "{path} tohum {seed}: {:?}\n{}", sides, merged.conflicts().next().unwrap().left);
            let text = choose(&merged.pieces, Side::Left);
            // İki tarafın değiştirdiği içe aktarma adları satır içinde yer değiştirebilir.
            let wrong = text.lines().zip(both.lines()).find(|(x, y)| sorted(x) != sorted(y));
            assert!(
                wrong.is_none() && text.len() == both.len(),
                "{path} tohum {seed} {:?} {:?}: {wrong:?} {sides:?}",
                merged.how,
                merged.reason
            );
        }
    }
}

fn lines_of(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// Rastgele satır siler, kopyalar, yer değiştirir. Sözdizimi bozulursa yeniden dener.
fn scramble(source: &str, lang: &Lang, dice: &mut Dice) -> String {
    loop {
        let mut lines = lines_of(source);
        for _ in 0..1 + dice.below(3) {
            let (at, len) = (dice.below(lines.len()), 1 + dice.below(12));
            let to = (at + len).min(lines.len());
            let part: Vec<&str> = lines[at..to].to_vec();
            match dice.below(3) {
                0 => drop(lines.drain(at..to)),
                1 => drop(lines.splice(to..to, part)),
                _ => {
                    lines.drain(at..to);
                    let place = dice.below(lines.len());
                    lines.splice(place..place, part);
                }
            }
            if lines.is_empty() {
                break;
            }
        }
        let text = lines.concat();
        if parse(lang, &text).is_some() {
            return text;
        }
    }
}

#[test]
fn laws_hold_for_any_change() {
    let mut uneven = 0;
    for (path, source) in FILES {
        let lang = Lang::for_path(path).unwrap();
        let read = |text: &str| parse(lang, text);
        for seed in seeds() {
            let mut dice = Dice(seed ^ 0xabcd);
            let (left, right) = (scramble(source, lang, &mut dice), scramble(source, lang, &mut dice));
            let name = format!("{path} tohum {seed}");

            // Bir taraf hiç dokunmamışsa öbür taraf harfi harfine kalır.
            for (l, r, whole) in [(&left[..], *source, &left), (*source, &right[..], &right), (&left[..], &left[..], &left)] {
                let merged = merge(lang, &read, source, l, r, true);
                assert!(merged.is_clean(), "{name}");
                assert_eq!(&choose(&merged.pieces, Side::Left), whole, "{name}");
            }

            let there = merge(lang, &read, source, &left, &right, true);
            let back = merge(lang, &read, source, &right, &left, true);
            for side in [Side::Left, Side::Right] {
                if there.how == How::Tree {
                    shape(lang, &choose(&there.pieces, side));
                }
            }
            // Taraflar yer değiştirince yalnızca eklenenlerin sırası değişebilir.
            if there.is_clean() && back.is_clean() && [there.how, back.how] == [How::Tree; 2] {
                let leaves = |text: &str| {
                    let mut out = shape(lang, text).tree;
                    out.sort_unstable();
                    out
                };
                assert_eq!(leaves(&choose(&there.pieces, Side::Left)), leaves(&choose(&back.pieces, Side::Left)), "{name}");
            }
            uneven += usize::from(there.is_clean() != back.is_clean());
        }
    }
    // Aynı satırların kopyalandığı dosyalarda satır eşlemesi yöne göre değişebilir.
    assert!(uneven * 50 <= FILES.len() * seeds().count(), "{uneven} birleştirme yöne bağlı");
}
