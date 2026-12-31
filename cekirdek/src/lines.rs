use std::collections::HashMap;

use crate::align::{rising, unique_pairs};

fn split(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// Bu kadar farklı satırdan sonra aranmaz, bölüm tümüyle değişmiş sayılır.
const FAR: isize = 3000;

/// `a`nın her satırının (ya da sözcüğünün) `b`deki karşılığı.
pub fn matches<'x>(a: &[&'x str], b: &[&'x str]) -> Vec<Option<usize>> {
    let mut ids: HashMap<&'x str, u32> = HashMap::new();
    let mut number = |line: &&'x str| {
        let next = ids.len() as u32;
        *ids.entry(line).or_insert(next)
    };
    let x: Vec<u32> = a.iter().map(&mut number).collect();
    let y: Vec<u32> = b.iter().map(&mut number).collect();
    let mut to = vec![None; a.len()];
    split_at_unique(&x, &y, 0, 0, &mut to);
    to
}

/// İki tarafta da bir kez geçen satırlardan bölünür, araları tek tek aranır.
fn split_at_unique(a: &[u32], b: &[u32], i0: usize, j0: usize, to: &mut [Option<usize>]) {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    (0..head).for_each(|k| to[i0 + k] = Some(j0 + k));
    (1..=tail).for_each(|k| to[i0 + a.len() - k] = Some(j0 + b.len() - k));
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let (i0, j0) = (i0 + head, j0 + head);
    if a.is_empty() || b.is_empty() {
        return;
    }
    let chain = rising(&unique_pairs(a, b));
    if chain.is_empty() {
        return myers(a, b, i0, j0, to);
    }
    let (mut i, mut j) = (0, 0);
    for &(x, y) in &chain {
        split_at_unique(&a[i..x], &b[j..y], i0 + i, j0 + j, to);
        to[i0 + x] = Some(j0 + y);
        (i, j) = (x + 1, y + 1);
    }
    split_at_unique(&a[i..], &b[j..], i0 + i, j0 + j, to);
}

/// Her adımda köşegen başına en uzak nokta saklanır.
fn myers(x: &[u32], y: &[u32], i0: usize, j0: usize, to: &mut [Option<usize>]) {
    let (n, m) = (x.len() as isize, y.len() as isize);
    let most = (n + m).min(FAR);
    let mut far = vec![0isize; (2 * most + 3) as usize];
    let mut trace: Vec<Vec<isize>> = Vec::new();
    let zero = most + 1;
    let mut found = false;
    'search: for d in 0..=most {
        trace.push(far[(zero - d - 1) as usize..=(zero + d + 1) as usize].to_vec());
        for k in (-d..=d).step_by(2) {
            let down = k == -d || k != d && far[(zero + k - 1) as usize] < far[(zero + k + 1) as usize];
            let mut i = if down { far[(zero + k + 1) as usize] } else { far[(zero + k - 1) as usize] + 1 };
            while i < n && i - k < m && x[i as usize] == y[(i - k) as usize] {
                i += 1;
            }
            far[(zero + k) as usize] = i;
            if i >= n && i - k >= m {
                found = true;
                break 'search;
            }
        }
    }
    if !found {
        return;
    }
    let (mut i, mut j) = (n, m);
    for (d, row) in trace.iter().enumerate().rev() {
        let d = d as isize;
        let at = |k: isize| row[(k + d + 1) as usize];
        let k = i - j;
        let down = k == -d || k != d && at(k - 1) < at(k + 1);
        let from = if down { k + 1 } else { k - 1 };
        let start = if d == 0 { 0 } else { at(from) };
        let (pi, pj) = if d == 0 { (0, 0) } else { (start, start - from) };
        while i > pi && j > pj && x[(i - 1) as usize] == y[(j - 1) as usize] {
            (i, j) = (i - 1, j - 1);
            to[i0 + i as usize] = Some(j0 + j as usize);
        }
        (i, j) = (pi, pj);
    }
}

/// Satır satır birleştirmenin parçası.
#[derive(Debug, PartialEq)]
pub enum Hunk<'a> {
    Same(Vec<&'a str>),
    Conflict { base: Vec<&'a str>, left: Vec<&'a str>, right: Vec<&'a str> },
}

/// Git'in yaptığı birleştirme.
pub fn merge<'a>(base: &'a str, left: &'a str, right: &'a str) -> Vec<Hunk<'a>> {
    let (b, l, r) = (split(base), split(left), split(right));
    let (to_left, to_right) = (matches(&b, &l), matches(&b, &r));
    let mut out: Vec<Hunk> = Vec::new();
    let keep = |lines: &[&'a str], out: &mut Vec<Hunk<'a>>| match out.last_mut() {
        Some(Hunk::Same(last)) => last.extend(lines),
        _ if lines.is_empty() => {}
        _ => out.push(Hunk::Same(lines.to_vec())),
    };
    let (mut i, mut j, mut k) = (0, 0, 0);
    loop {
        let stable = (i..b.len()).find(|&at| to_left[at].is_some() && to_right[at].is_some());
        let (ni, nj, nk) = stable.map_or((b.len(), l.len(), r.len()), |at| (at, to_left[at].unwrap(), to_right[at].unwrap()));
        let (x, y, z) = (&b[i..ni], &l[j..nj], &r[k..nk]);
        if y == z || z == x {
            keep(y, &mut out);
        } else if y == x {
            keep(z, &mut out);
        } else {
            out.push(Hunk::Conflict { base: x.to_vec(), left: y.to_vec(), right: z.to_vec() });
        }
        let Some(at) = stable else { break };
        keep(&b[at..=at], &mut out);
        (i, j, k) = (at + 1, nj + 1, nk + 1);
    }
    out
}

pub fn clean(base: &str, left: &str, right: &str) -> Option<String> {
    let hunks = merge(base, left, right);
    match &hunks[..] {
        [] => Some(String::new()),
        [Hunk::Same(lines)] => Some(lines.concat()),
        _ => None,
    }
}
