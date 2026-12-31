//! `olcum <depo>... [--mergiraf yol] [--goster n] [--yaz klasör | --oku klasör]`
//!
//! Git'in çakışmayla bıraktığı eski birleştirmeleri yeniden yapar, çıkan sonucu insanın kaydettiğiyle karşılaştırır.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use kaynak_cekirdek::lang::Lang;
use kaynak_cekirdek::render::{Piece, Side, choose, read_markers};
use kaynak_cekirdek::tree::{Shape, build};
use kaynak_cekirdek::{improve, parse::parse};

struct Case {
    repo: String,
    commit: String,
    path: String,
    /// Ortak ata, sol, sağ, insanın sonucu.
    blobs: [String; 4],
}

fn git(repo: &str, args: &[&str], input: Option<Vec<u8>>) -> Vec<u8> {
    let mut child = Command::new("git")
        .args(["-C", repo])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("git bulunamadı");
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input.unwrap_or_default());
    });
    let mut out = Vec::new();
    child.stdout.take().unwrap().read_to_end(&mut out).unwrap();
    writer.join().unwrap();
    child.wait().unwrap();
    out
}

fn cases(repo: &str) -> Vec<Case> {
    let log = String::from_utf8(git(repo, &["log", "--merges", "--format=%H %P"], None)).unwrap();
    let merges: Vec<Vec<&str>> = log.lines().map(|line| line.split(' ').collect()).filter(|ids: &Vec<&str>| ids.len() == 3).collect();
    let input = merges.iter().map(|ids| format!("{} {}\n", ids[1], ids[2])).collect::<String>();
    let out = git(repo, &["merge-tree", "--write-tree", "--no-messages", "--stdin"], Some(input.into_bytes()));
    let mut fields = out.split(|byte| *byte == 0).map(|field| String::from_utf8_lossy(field).into_owned());
    let mut found = Vec::new();
    for ids in &merges {
        let Some(_status) = fields.next() else { break };
        fields.next();
        let mut files: BTreeMap<String, [Option<String>; 3]> = BTreeMap::new();
        while let Some(line) = fields.next().filter(|line| !line.is_empty()) {
            let (info, path) = line.split_once('\t').unwrap();
            let info: Vec<&str> = info.split(' ').collect();
            files.entry(path.to_owned()).or_default()[info[2].parse::<usize>().unwrap() - 1] = Some(info[1].to_owned());
        }
        for (path, stages) in files {
            if let [Some(base), Some(left), Some(right)] = stages
                && Lang::for_path(&path).is_some()
                // Elle birleştirilmez, yeniden üretilir.
                && !path.ends_with("package-lock.json")
            {
                let blobs = [base, left, right, format!("{}:{path}", ids[0])];
                found.push(Case { repo: repo.to_owned(), commit: ids[0].to_owned(), path, blobs });
            }
        }
    }
    found
}

fn contents(repo: &str, names: &[&str]) -> Vec<Option<String>> {
    let input = names.iter().map(|name| format!("{name}\n")).collect::<String>();
    let out = git(repo, &["cat-file", "--batch"], Some(input.into_bytes()));
    let mut reader = BufReader::new(&out[..]);
    names
        .iter()
        .map(|_| {
            let mut head = String::new();
            reader.read_line(&mut head).unwrap();
            let size: usize =
                head.trim_end().strip_suffix(" missing").map_or_else(|| head.trim_end().rsplit(' ').next()?.parse().ok(), |_| None)?;
            let mut bytes = vec![0; size + 1];
            reader.read_exact(&mut bytes).unwrap();
            bytes.pop();
            String::from_utf8(bytes).ok()
        })
        .collect()
}

#[derive(Default, Clone)]
struct Tally {
    /// Çakışmasız: insanınkiyle harfi harfine, yalnızca biçimi, yalnızca sırası farklı, içeriği farklı.
    exact: usize,
    alike: usize,
    order: usize,
    differs: usize,
    conflict: usize,
    lines: usize,
    time: Vec<Duration>,
}

impl Tally {
    fn add(&mut self, result: &Outcome) {
        match result.verdict {
            Verdict::Exact => self.exact += 1,
            Verdict::Alike => self.alike += 1,
            Verdict::Order => self.order += 1,
            Verdict::Differs => self.differs += 1,
            Verdict::Conflict => self.conflict += 1,
        }
        self.lines += result.lines;
        self.time.push(result.time);
    }

    fn row(&self, name: &str) -> String {
        let mut time = self.time.clone();
        time.sort();
        let at = |part: f64| time.get((time.len() as f64 * part) as usize).copied().unwrap_or_default().as_secs_f64() * 1000.0;
        format!(
            "{name:<12} çözdü {:>5}  aynısı {:>5}  biçim {:>4}  sıra {:>4}  başka {:>4}  çakışma {:>5}  çakışan satır {:>7}  ortanca {:.1} ms, %99 {:.0} ms",
            self.exact + self.alike + self.order + self.differs,
            self.exact,
            self.alike,
            self.order,
            self.differs,
            self.conflict,
            self.lines,
            at(0.5),
            at(0.99)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Verdict {
    Exact,
    Alike,
    Order,
    Differs,
    Conflict,
}

/// Vakanın sırası, bizim sonuç, `mergiraf`ınki, git'in çakışan satırı.
type Row = (usize, Outcome, Option<Outcome>, usize);

struct Outcome {
    verdict: Verdict,
    lines: usize,
    time: Duration,
}

fn shape(lang: &Lang, text: &str) -> Option<Shape> {
    let raw = parse(lang, text)?;
    let mut out = Shape::default();
    out.add(&build(&raw, text, lang));
    Some(out)
}

fn judge(lang: &Lang, text: &str, human: &str) -> Verdict {
    if text == human {
        return Verdict::Exact;
    }
    let (a, b) = (shape(lang, text), shape(lang, human));
    let sorted = |shape: &Option<Shape>| {
        let mut out = shape.as_ref().map(|shape| shape.tree.clone()).unwrap_or_default();
        out.sort_unstable();
        out
    };
    match (&a, &b) {
        (Some(x), Some(y)) if x == y => Verdict::Alike,
        (Some(_), Some(_)) if sorted(&a) == sorted(&b) => Verdict::Order,
        _ => Verdict::Differs,
    }
}

/// Git'in kendi sonucu.
fn plain(folder: &Path, texts: &[String; 4]) -> Vec<Piece> {
    std::fs::create_dir_all(folder).unwrap();
    let files = ["ata.txt", "sol.txt", "sag.txt"].map(|name| folder.join(name));
    files.iter().zip(texts).for_each(|(file, text)| std::fs::write(file, text).unwrap());
    let args = ["merge-file", "-p", "--diff3", "--diff-algorithm=histogram", "--marker-size=60"];
    let out = Command::new("git").args(args).args([&files[1], &files[0], &files[2]]).stderr(Stdio::null()).output().unwrap();
    files.iter().for_each(|file| std::fs::remove_file(file).unwrap());
    read_markers(&String::from_utf8_lossy(&out.stdout), 60)
}

fn mergiraf(program: &str, folder: &Path, case: &Case, texts: &[String; 4], lang: &Lang) -> Outcome {
    let name = Path::new(&case.path).file_name().unwrap().to_string_lossy();
    let files = ["ata", "sol", "sag"].map(|side| {
        let folder = folder.join(side);
        std::fs::create_dir_all(&folder).unwrap();
        folder.join(&*name)
    });
    files.iter().zip(texts).for_each(|(file, text)| std::fs::write(file, text).unwrap());
    let from = Instant::now();
    let out = Command::new(program).args(["merge", "--timeout", "10000"]).args(&files).stderr(Stdio::null()).output().unwrap();
    let time = from.elapsed();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Outcome { verdict: judge(lang, &text, &texts[3]), lines: 0, time };
    }
    let mut side = 0;
    let mut lines = 0;
    for line in text.lines() {
        match line.get(..7) {
            Some("<<<<<<<") => side = 1,
            Some("|||||||") => side = 2,
            Some("=======") if side > 0 => side = 3,
            Some(">>>>>>>") => side = 0,
            _ => lines += usize::from(side == 1 || side == 3),
        }
    }
    Outcome { verdict: Verdict::Conflict, lines, time }
}

fn collect(repos: &[String]) -> Vec<(Case, [String; 4])> {
    std::thread::scope(|scope| {
        let threads: Vec<_> = repos
            .iter()
            .map(|repo| {
                scope.spawn(move || {
                    let found = cases(repo);
                    let names: Vec<&str> = found.iter().flat_map(|case| case.blobs.iter().map(String::as_str)).collect();
                    let mut texts = contents(repo, &names).into_iter();
                    let mut out = Vec::new();
                    for case in found {
                        let four: Vec<_> = texts.by_ref().take(4).collect();
                        if let [Some(b), Some(l), Some(r), Some(human)] = &four[..]
                            && !human.contains("\n<<<<<<< ")
                        {
                            out.push((case, [b, l, r, human].map(String::clone)));
                        }
                    }
                    out
                })
            })
            .collect();
        threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
    })
}

/// `--yaz` ile kaydedilen dosyaları okur.
fn load(folder: &Path) -> Vec<(Case, [String; 4])> {
    let count = std::fs::read_dir(folder).unwrap().count();
    let read = |at: usize| {
        let read = |name: &str| std::fs::read_to_string(folder.join(at.to_string()).join(name)).unwrap();
        let [repo, commit, path] = read("yol").split('\n').map(str::to_owned).collect::<Vec<_>>().try_into().unwrap();
        (Case { repo, commit, path, blobs: Default::default() }, ["ata", "sol", "sag", "insan"].map(read))
    };
    (0..count).map(read).collect()
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let (mut repos, mut rival, mut show, mut dump, mut saved) = (Vec::new(), None, 0, None, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mergiraf" => rival = args.next(),
            "--goster" => show = args.next().and_then(|n| n.parse().ok()).unwrap_or(10),
            "--yaz" => dump = args.next(),
            "--oku" => saved = args.next(),
            _ => repos.push(arg),
        }
    }
    let work = if let Some(folder) = &saved { load(Path::new(folder)) } else { collect(&repos) };
    println!("git'in çakışmayla bıraktığı {} dosya", work.len());

    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Row>> = Mutex::new(Vec::new());
    let reasons: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());
    let folder = std::env::temp_dir().join(format!("olcum-{}", std::process::id()));
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(2).max(1));
    std::thread::scope(|scope| {
        for id in 0..threads {
            let (next, results, reasons, work, rival) = (&next, &results, &reasons, &work, &rival);
            let folder = folder.join(id.to_string());
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, move || {
                    while let Some((at, (case, texts))) =
                        Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|at| Some((at, work.get(at)?)))
                    {
                        let lang = Lang::for_path(&case.path).unwrap();
                        let [base, left, right, human] = texts;
                        let plain = plain(&folder, texts);
                        let git = plain.iter().map(|piece| if let Piece::Conflict(conflict) = piece { conflict.lines() } else { 0 }).sum();
                        let from = Instant::now();
                        let merged = improve(lang, &|text| parse(lang, text), [base, left, right], plain, false);
                        let time = from.elapsed();
                        *reasons.lock().unwrap().entry(merged.reason.map_or("Ağaç".into(), |reason| format!("{reason:?}"))).or_default() +=
                            1;
                        let lines = merged.conflicts().map(|conflict| conflict.lines()).sum();
                        let text = choose(&merged.pieces, Side::Left);
                        let verdict = if lines == 0 { judge(lang, &text, human) } else { Verdict::Conflict };
                        let own = Outcome { verdict, lines, time };
                        let other = rival.as_ref().map(|program| mergiraf(program, &folder, case, texts, lang));
                        results.lock().unwrap().push((at, own, other, git));
                    }
                })
                .unwrap();
        }
    });
    let _ = std::fs::remove_dir_all(&folder);
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(at, ..)| *at);

    let (mut own, mut other) = (Tally::default(), Tally::default());
    let mut by_lang: BTreeMap<&str, (Tally, Tally)> = BTreeMap::new();
    let mut table: BTreeMap<String, usize> = BTreeMap::new();
    let mut plain = 0;
    for (at, mine, theirs, git) in &results {
        let lang = Lang::for_path(&work[*at].0.path).unwrap().name;
        own.add(mine);
        by_lang.entry(lang).or_default().0.add(mine);
        plain += git;
        if let Some(theirs) = theirs {
            other.add(theirs);
            by_lang.entry(lang).or_default().1.add(theirs);
            *table.entry(format!("{:?} / {:?}", mine.verdict, theirs.verdict)).or_default() += 1;
        }
    }
    println!("git: çakışan satır {plain}");
    println!("{}", own.row("kaynak"));
    if rival.is_some() {
        println!("{}", other.row("mergiraf"));
    }
    for (lang, (own, other)) in &by_lang {
        println!("  {}", own.row(lang));
        if rival.is_some() {
            println!("  {}", other.row("  mergiraf"));
        }
    }
    println!("neden: {:?}", reasons.into_inner().unwrap());
    println!("kaynak / mergiraf: {table:#?}");

    let name = |at: usize| {
        let case = &work[at].0;
        format!("#{at} {} {} {}", Path::new(&case.repo).file_name().unwrap().to_string_lossy(), &case.commit[..8], case.path)
    };
    for (at, ..) in results.iter().filter(|(_, mine, ..)| mine.verdict == Verdict::Differs).take(show) {
        println!("başka: {}", name(*at));
    }
    for (at, ..) in results.iter().filter(|(_, mine, ..)| mine.verdict == Verdict::Alike).take(show) {
        println!("biçim: {}", name(*at));
    }
    results.sort_by_key(|(_, mine, ..)| std::cmp::Reverse(mine.time));
    for (at, mine, ..) in results.iter().take(5) {
        println!("yavaş: {} {:?}", name(*at), mine.time);
    }
    for (at, mine, theirs, _) in &results {
        let Some(theirs) = theirs else { continue };
        if mine.verdict == Verdict::Conflict && matches!(theirs.verdict, Verdict::Exact | Verdict::Alike | Verdict::Order) {
            println!("mergiraf çözdü: {}", name(*at));
        }
        if mine.verdict == Verdict::Differs && matches!(theirs.verdict, Verdict::Exact | Verdict::Alike | Verdict::Order) {
            println!("mergiraf doğru: {}", name(*at));
        }
    }
    if let Some(folder) = dump {
        for (at, (_, texts)) in work.iter().enumerate() {
            let folder = Path::new(&folder).join(at.to_string());
            std::fs::create_dir_all(&folder).unwrap();
            for (name, text) in ["ata", "sol", "sag", "insan"].iter().zip(texts) {
                std::fs::write(folder.join(name), text).unwrap();
            }
            let case = &work[at].0;
            std::fs::write(folder.join("yol"), [&case.repo[..], &case.commit, &case.path].join("\n")).unwrap();
        }
    }
}
