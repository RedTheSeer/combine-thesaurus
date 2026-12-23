//! Turns dictionary phonetics into something you can just read out: "traj-ih-KOM-ik".
use alloc::{string::String, vec::Vec};

#[derive(Clone, Copy, PartialEq)]
pub struct Ph { pub s: &'static str, pub vowel: bool, pub stress: u8 }
// symbol, plain spelling inside a closed syllable, plain spelling at the end of an open one
const VOWELS: &[(&str, &str, &str)] = &[
    ("eɪ", "ay", "ay"), ("aɪ", "y", "y"), ("ɔɪ", "oy", "oy"), ("əʊ", "oh", "oh"), ("aʊ", "ow", "ow"), ("ɪə", "eer", "eer"),
    ("eə", "air", "air"), ("ʊə", "oor", "oor"), ("ɛə", "air", "air"), ("ɛː", "air", "air"), ("iː", "ee", "ee"), ("ɑː", "ah", "ah"),
    ("ɔː", "aw", "aw"), ("uː", "oo", "oo"), ("ɜː", "ur", "ur"), ("ɪ", "i", "ih"), ("i", "ee", "ee"), ("e", "e", "eh"), ("ɛ", "e", "eh"),
    ("æ", "a", "a"), ("a", "a", "a"), ("ɒ", "o", "o"), ("ʊ", "uu", "uu"), ("u", "oo", "oo"), ("ʌ", "u", "uh"), ("ə", "u", "uh"), ("ɐ", "u", "uh"),
];
const CONS: &[(&str, &str)] = &[
    ("tʃ", "ch"), ("dʒ", "j"), ("ʃ", "sh"), ("ʒ", "zh"), ("θ", "th"), ("ð", "th"), ("ŋ", "ng"), ("ɡ", "g"), ("g", "g"), ("j", "y"), ("ɹ", "r"),
    ("p", "p"), ("b", "b"), ("t", "t"), ("d", "d"), ("k", "k"), ("f", "f"), ("v", "v"), ("s", "s"), ("z", "z"), ("h", "h"), ("m", "m"),
    ("n", "n"), ("l", "l"), ("r", "r"), ("w", "w"), ("x", "kh"),
];
pub fn parse(ipa: &str) -> Vec<Ph> {
    let (mut o, mut r, mut st) = (Vec::new(), ipa, 0);
    'next: while !r.is_empty() {
        for (m, v) in [("ˈ", 2), ("ˌ", 1)] { if let Some(t) = r.strip_prefix(m) { st = v; r = t; continue 'next } }
        for (s, _, _) in VOWELS { if let Some(t) = r.strip_prefix(s) { o.push(Ph { s, vowel: true, stress: st }); st = 0; r = t; continue 'next } }
        for (s, _) in CONS { if let Some(t) = r.strip_prefix(s) { o.push(Ph { s, vowel: false, stress: st }); st = 0; r = t; continue 'next } }
        r = &r[r.chars().next().map_or(1, |c| c.len_utf8())..];
    }
    // a stress mark belongs to the vowel of its syllable
    let mut held = 0;
    for p in o.iter_mut() { held = held.max(p.stress); p.stress = 0; if p.vowel { p.stress = held; held = 0 } }
    o
}
fn onset_ok(c: &[Ph]) -> bool {
    let s: Vec<&str> = c.iter().map(|p| p.s).collect();
    let liquid = |x: &str| matches!(x, "r" | "ɹ" | "l" | "w" | "j");
    match s[..] {
        [] => true,
        [x] => x != "ŋ" && x != "ʒ",
        ["s", x] => matches!(x, "p" | "t" | "k" | "m" | "n" | "l" | "w"),
        ["t" | "d" | "θ", "l"] => false,
        [x, y] => liquid(y) && !liquid(x) && !matches!(x, "ŋ" | "tʃ" | "dʒ" | "h" | "z" | "ð") && (y != "w" || matches!(x, "t" | "k" | "d" | "ɡ")) && (!matches!(x, "m" | "n" | "v") || y == "j"),
        ["s", "t", "l"] => false,
        ["s", "p" | "t" | "k", y] => liquid(y),
        _ => false,
    }
}
fn syllables(p: &[Ph], tail: bool) -> Vec<(usize, usize)> {
    let v: Vec<usize> = (0..p.len()).filter(|&i| p[i].vowel).collect();
    let mut cuts = alloc::vec![0];
    for w in v.windows(2) {
        let (from, to) = (w[0] + 1, w[1]);
        let mut c = from;
        while !onset_ok(&p[c..to]) || p[to].stress == 0 && to - c == 2 && p[c + 1].s == "w" { c += 1 }
        if tail && Some(&to) == v.last() && to > from { c = to - 1 } // life-less, not li-fless
        // a short stressed vowel holds on to its consonant: GID-ee, not GI-dee
        let short = !p[w[0]].s.ends_with('ː') && p[w[0]].s.chars().count() == 1;
        if short && c == from && c < to && p[w[1]].stress == 0 && p[w[0]].stress > 0 { c += 1 }
        cuts.push(c);
    }
    cuts.push(p.len());
    cuts.windows(2).map(|w| (w[0], w[1])).collect()
}
fn respell(p: &[Ph], tail: bool) -> String {
    let sy = syllables(p, tail);
    let mut out = String::new();
    for (n, &(a, b)) in sy.iter().enumerate() {
        let mut t = String::new();
        let mut loud = false;
        for i in a..b {
            if p[i].vowel {
                loud |= p[i].stress == 2;
                let e = VOWELS.iter().find(|v| v.0 == p[i].s).unwrap();
                let (first, open) = (i == a, i + 1 == b);
                t.push_str(match (e.0, first, open) {
                    ("ɪə", _, _) if p[i].stress == 0 => if open { "ee-uh" } else { "ee-u" },
                    ("aɪ", true, _) => "eye",
                    ("aɪ", _, false) => "ye",
                    ("ə" | "ɐ", _, false) if p[i + 1].s == "l" => "u",
                    _ if open => e.2,
                    _ => e.1,
                });
                if e.0 == "aɪ" && !open && !first { // "tyde": the e goes after the consonants
                    t.pop();
                    for q in i + 1..b { t.push_str(spell(p[q].s)) }
                    t.push('e');
                    break;
                }
            } else {
                t.push_str(if p[i].s == "s" && i + 1 == b && i > a && p[i - 1].vowel { "ss" } else { spell(p[i].s) });
            }
        }
        if n > 0 { out.push('-') }
        if loud || sy.len() == 1 { out.push_str(&t.to_uppercase()) } else { out.push_str(&t) }
    }
    out
}
fn spell(s: &str) -> &'static str { CONS.iter().find(|c| c.0 == s).map_or("", |c| c.1) }
/// Reads a whole entry, which may be two words.
pub fn say(w: &str, ipa: &str) -> String {
    let tail = ["less", "ness", "ful", "ly", "ment", "like", "ship", "some", "wards"].iter().any(|t| w.ends_with(t));
    ipa.split(' ').map(|p| respell(&parse(p), tail)).collect::<Vec<_>>().join(" ")
}
/// The dictionary marks stress on the vowel; everyone else marks it on the syllable.
pub fn tidy(ipa: &str) -> String { ipa.split(' ').map(|p| write(&parse(p))).collect::<Vec<_>>().join(" ") }
pub fn write(p: &[Ph]) -> String {
    let sy = syllables(p, false);
    let mut o = String::new();
    for (a, b) in &sy {
        match p[*a..*b].iter().map(|x| x.stress).max() { Some(2) if sy.len() > 1 => o.push('ˈ'), Some(1) => o.push('ˌ'), _ => {} }
        for x in &p[*a..*b] { o.push_str(match x.s { "ɐ" => "ə", "ɹ" => "r", "ɛ" => "e", s => s }) }
    }
    o
}
/// For each sound, the letter of the spelling it comes from.
pub fn align(w: &[u8], p: &[Ph]) -> Vec<usize> {
    let (n, m) = (w.len(), p.len());
    let fit = |c: u8, p: &Ph| -> i32 {
        if p.vowel { return if b"aeiou".contains(&c) { 0 } else if matches!(c, b'y' | b'w' | b'r') { 2 } else { 9 } }
        let ok: &[u8] = match p.s { "tʃ" => b"ct", "dʒ" => b"gjd", "ʃ" => b"stc", "ʒ" => b"sgz", "θ" | "ð" => b"t", "ŋ" => b"n", "ɡ" | "g" => b"g",
            "j" => b"yuei", "ɹ" | "r" => b"r", "k" => b"kcqx", "f" => b"fp", "s" => b"scz", "z" => b"zsx", "v" => b"vf", "w" => b"wuo", "t" => b"td", s => s.as_bytes() };
        if ok.contains(&c) { 0 } else { 9 }
    };
    let id = |i: usize, j: usize| i * (m + 1) + j;
    let mut c = alloc::vec![9999i32; (n + 1) * (m + 1)];
    let mut from = alloc::vec![0u8; c.len()];
    c[0] = 0;
    for i in 0..=n { for j in 0..=m {
        let here = c[id(i, j)];
        if i < n && here + 3 < c[id(i + 1, j)] { c[id(i + 1, j)] = here + 3; from[id(i + 1, j)] = 1 } // silent letter
        if i < n && j < m { let v = here + fit(w[i], &p[j]); if v < c[id(i + 1, j + 1)] { c[id(i + 1, j + 1)] = v; from[id(i + 1, j + 1)] = 2 } }
        if j < m && i > 0 && here + 4 < c[id(i, j + 1)] { c[id(i, j + 1)] = here + 4; from[id(i, j + 1)] = 3 } // two sounds, one letter
    } }
    let (mut i, mut j, mut o) = (n, m, alloc::vec![0; m]);
    while i > 0 || j > 0 {
        match from[id(i, j)] { 1 => i -= 1, 2 => { i -= 1; j -= 1; o[j] = i } 3 => { j -= 1; o[j] = i - 1 } _ => break }
    }
    o
}
