//! From a plain text file as it is found at Project Gutenberg to a text that can be set in type.
//! One line for each thing, its kind in the first letter:
//! C chapter (a new page)  D what stands under a chapter's name  S smaller heading  P paragraph  Q set in from both sides
//! V line of verse (second letter: how far in, a = 0)  T row of a table (cells: column, TAB, text, ...)  N note  G a gap  B a break in the story
use std::collections::HashSet;

/// UTF-8 if it is that, else the old Windows page
pub fn decode(b: &[u8]) -> String { let s = page(b); if !s.contains("&1") { return s; } let mut o = String::new(); let mut r = &s[..]; while let Some(i) = r.find("&1") { o.push_str(&r[..i]); let t = &r[i + 1..]; match t.split_once(';') { Some((n, z)) if n.len() == 3 && n.parse::<u8>().is_ok() => { o.push_str(&page(&[n.parse().unwrap()])); r = z; } _ => { o.push('&'); r = t; } } } o + r }
fn page(b: &[u8]) -> String {
    let b = b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b);
    if let Ok(s) = std::str::from_utf8(b) { return s.replace('\r', ""); }
    const HI: [char; 32] = ['€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ'];
    b.iter().filter(|c| **c != b'\r').map(|&c| if (0x80..0xa0).contains(&c) { HI[c as usize - 0x80] } else { c as char }).collect()
}
/// what the file says of itself: title, author
pub fn about(s: &str) -> (Option<String>, Option<String>) {
    let f = |k: &str| s.lines().take(300).find_map(|l| l.strip_prefix(k)).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    (f("Title:"), f("Author:"))
}
/// the work alone, without what was put before and after it
pub fn body(s: &str) -> Vec<&str> {
    let l: Vec<&str> = s.lines().collect(); let up = |i: usize| l[i].trim_start().to_uppercase();
    let mut a = 0; let mut b = l.len();
    for i in 0..l.len().min(700) { let u = up(i); if u.starts_with('*') && u.contains("START OF") && u.contains("GUTENBERG") { a = i + 1; if !u.trim_end().ends_with('*') { for k in i + 1..(i + 5).min(l.len()) { if l[k].contains("***") { a = k + 1; break; } } } } else if u.starts_with("*END") && u.contains("SMALL PRINT") { a = i + 1; } }
    for i in (a..l.len()).rev() { let u = up(i); if u.starts_with('*') && u.contains("END OF") && u.contains("GUTENBERG") { b = i; } else if (u.starts_with("END OF") || u.starts_with("END OF THE")) && u.contains("GUTENBERG") { b = i; } if b - a > 200 && b < l.len() && i + 60 < b { break; } }
    l[a..b].to_vec()
}
fn letters(s: &str) -> usize { s.chars().filter(|c| c.is_alphabetic()).count() }
fn loud(s: &str) -> bool { letters(s) > 1 && !s.chars().any(|c| c.is_lowercase()) }
fn numeral(s: &str) -> bool { let t = s.trim().trim_matches(|c: char| ".-—_[]()".contains(c)).trim(); !t.is_empty() && t.len() < 9 && (t.chars().all(|c| "IVXLC".contains(c)) || t.chars().all(|c| c.is_ascii_digit())) }
const HEADS: [&str; 34] = ["CHAPTER", "BOOK", "PART", "CANTO", "LETTER", "STAVE", "ACT", "VOLUME", "PREFACE", "INTRODUCTION", "INTRODUCTORY", "EPILOGUE", "PROLOGUE", "APPENDIX", "LECTURE", "ADVENTURE", "FOREWORD", "CONCLUSION", "DEDICATION", "FOOTNOTES", "NOTES", "INDEX", "GLOSSARY", "POSTSCRIPT", "PROEM", "ETYMOLOGY", "EXTRACTS", "CONTENTS", "ARGUMENT", "ADVERTISEMENT", "THE FIRST BOOK", "FIRST PART", "SECOND PART", "FIT"];
/// does this line name a part of the book?
fn names(s: &str) -> bool { let t = s.trim().trim_start_matches(['_', '=', '"', '“']); let u = t.to_uppercase(); HEADS.iter().any(|h| u.strip_prefix(h).is_some_and(|r| match r.chars().next() { None => true, Some(c) => !c.is_alphanumeric() && c != '\'' && c != '’' && c != ',' })) && (loud(t) || t.chars().next().is_some_and(|c| c.is_uppercase())) && !(t.len() > 40 && !loud(t) && t.ends_with(|c| c == '.' || c == ',' || c == ';') && t.split_whitespace().count() > 9) }
struct Block<'a> { l: Vec<&'a str>, gap: usize }
fn blocks<'a>(l: &[&'a str]) -> Vec<Block<'a>> { let mut v: Vec<Block> = vec![]; let mut gap = 9; let mut open = false; for s in l { if s.trim().is_empty() { gap += 1; open = false; } else { if !open { v.push(Block { l: vec![], gap }); open = true; } gap = 0; v.last_mut().unwrap().l.push(s.trim_end()); } } v }
fn indent(s: &str) -> usize { s.chars().take_while(|c| *c == ' ').count() }
fn wide(s: &str) -> usize { s.chars().count() }
/// broken only where the line was full: then it is prose, and the breaks mean nothing. Verse begins its lines with capitals; prose does so only by chance
fn flows(l: &[&str], w: usize) -> bool { if l.len() < 2 { return true; }
    let big = l.iter().map(|s| wide(s.trim())).max().unwrap(); let caps = l[1..].iter().filter(|s| s.trim_start().trim_start_matches(['_', '"', '“', '\'', '‘', '(', '[']).chars().next().is_some_and(|c| c.is_uppercase())).count(); let mean = l[..l.len() - 1].iter().map(|s| wide(s.trim())).sum::<usize>() / (l.len() - 1);
    if l.len() > 2 && caps * 10 >= (l.len() - 1) * 8 && big < 64 { return false; }
    if big >= 38 && caps * 2 < l.len() - 1 + (l.len() == 2) as usize && mean * 100 >= big * 76 && (l.len() > 2 || wide(l[0].trim()) > 44) { return true; } let mut full = 0; for k in 0..l.len() - 1 { let next = l[k + 1].trim_start(); let word = next.split([' ', '-']).next().map(wide).unwrap_or(0); if wide(l[k]) + 1 + word + 3 > w { full += 1; } } full * 3 >= (l.len() - 1) * 2 }
/// columns, held apart by blanks
fn tabular(l: &[&str]) -> bool { let n = l.iter().filter(|s| { let t = s.trim(); t.contains("   ") || t.contains('|') || t.contains(". . . .") || t.contains("......") }).count(); l.len() > 1 && n * 2 >= l.len() || l.len() == 1 && l[0].trim().contains("     ") && wide(l[0].trim()) > 24 }
fn cells(s: &str) -> String { let s = s.replace('|', "   "); let c: Vec<char> = s.chars().collect(); let mut o = String::new(); let mut i = 0; while i < c.len() { while i < c.len() && c[i] == ' ' { i += 1; } if i >= c.len() { break; } let a = i; let mut t = String::new(); while i < c.len() && !(c[i] == ' ' && (i + 1 >= c.len() || c[i + 1] == ' ')) { t.push(c[i]); i += 1; } if t.chars().any(|c| !"-=_+".contains(c)) { if !o.is_empty() { o.push('\t'); } o.push_str(&format!("{a}\t{}", tidy(&t))); } } o }

/// quotation marks that lean the right way, dashes that are dashes
pub fn tidy(s: &str) -> String {
    let c: Vec<char> = s.chars().collect(); let mut o = String::with_capacity(s.len() + 16); let mut i = 0; let mut space = false;
    while i < c.len() {
        let ch = c[i]; let before = c[..i].iter().rev().find(|c| **c != '_').copied().unwrap_or(' '); let opens = before.is_whitespace() || "([{—-“‘\"".contains(before) && !(before == '"' && i > 1 && c[i - 1] == '"' && c[..i - 1].iter().rev().find(|c| **c != '_').is_some_and(|c| !c.is_whitespace() && *c != '-'));
        match ch {
            ' ' | '\t' | '\n' => { if !space && !o.is_empty() { o.push(' '); } space = true; i += 1; continue; }
            '-' if c.get(i + 1) == Some(&'-') => { let mut n = 0; while c.get(i) == Some(&'-') { n += 1; i += 1; } while o.ends_with(' ') && n < 4 { o.pop(); } o.push('—'); if n >= 4 { o.push('—'); } else { while c.get(i) == Some(&' ') { i += 1; } } space = false; continue; }
            '"' => { let next = c.get(i + 1).copied().unwrap_or(' '); o.push(if opens && !next.is_whitespace() || (i == 0) { '“' } else { '”' }); }
            '\'' | '`' => { let rest: String = c[i + 1..].iter().take(7).collect::<String>().to_lowercase(); let cut = ["tis", "twas", "twere", "twill", "em ", "em,", "em.", "im ", "ere", "neath", "gainst", "cause", "bout", "til "].iter().any(|k| rest.starts_with(k)) || rest.starts_with(|c: char| c.is_ascii_digit()); o.push(if ch == '`' || (opens && !cut && !rest.starts_with(' ') && !rest.is_empty()) { '‘' } else { '’' }); }
            '=' => {}
            _ => o.push(ch) }
        space = false; i += 1;
    }
    let mut o = o.trim().replace("[OE]", "Œ").replace("[oe]", "œ").replace("[AE]", "Æ").replace("[ae]", "æ").replace("“‘ ", "“‘").replace(" . . .", " …").replace("....", "….").replace("...", "…");
    if o.matches('_').count() % 2 == 1 { o = o.replace('_', ""); } o
}
fn chaff(t: &str, early: bool) -> bool { let u = t.to_lowercase(); u.contains("project gutenberg") || u.contains("gutenberg.org") || u.contains("gutenberg.net") || u.contains("transcriber") || u.contains("pgdp") || u.contains("proofread") || (early && ["produced by", "e-text prepared", "etext prepared", "transcribed ", "this etext", "this ebook", "html version", "scanned", "prepared by", "[note:", "[updater", "note: images", "editorial note: ", "last updated", "text file"].iter().any(|k| u.starts_with(k) || (u.len() < 400 && *k == "this etext" && u.contains(k)))) }
/// title and author are printed on a title page of our own: what only says them again may go
fn echoes(l: &[&str], said: &HashSet<String>) -> bool { let mut n = 0; let mut k = 0; for w in l.iter().flat_map(|s| s.split(|c: char| !c.is_alphanumeric())).filter(|w| !w.is_empty()) { n += 1; let u = w.to_lowercase(); if said.contains(&u) || w.chars().all(|c| "IVXLCDM0123456789".contains(c)) { k += 1; } } n == 0 || k * 10 >= n * 7 }
const PLAIN: &str = "by the of and a an in or to from with translated translation translator edited editor selected done into english prose verse volume vol book complete edition second third first series novel illustrated illustrations author author's mr mrs esq m d a b etc one two three four five six part parts unabridged london new york press company co sons publishers copyright printed rendered rev sir introduction notes";

/// a line named by its text: "=whole line" or "some of it", "#2" the second such
fn find(o: &[String], k: &str) -> Vec<usize> { let (k, n) = k.split_once('#').map(|(a, b)| (a, b.parse().unwrap_or(1))).unwrap_or((k, 1usize)); let f = |s: &String| match k.strip_prefix('=') { Some(w) => s[1..].trim_end_matches('.') == w.trim_end_matches('.'), None => s.contains(k) }; o.iter().enumerate().filter(|q| f(q.1)).map(|q| q.0).skip(n - 1).collect() }
/// for the books that were chosen by hand: where the work begins and ends, and what lies between that is not wanted ("from>to")
pub fn cut(t: &str, from: &str, to: &str, out: &str) -> Result<String, String> { let mut o: Vec<String> = t.lines().map(String::from).collect(); if !out.is_empty() { let (a, b) = out.split_once('>').unwrap(); let i = *find(&o, a).first().ok_or(format!("no {a}"))?; let j = *find(&o, b).iter().find(|j| **j > i).ok_or(format!("no {b}"))?; o.drain(i..j); }
    if !from.is_empty() { let i = *find(&o, from).first().ok_or(format!("no {from}"))?; o.drain(..i); if o[0].starts_with(['D', 'S']) { o[0].replace_range(0..1, "C"); } } if !to.is_empty() { let i = *find(&o, to).last().ok_or(format!("no {to}"))?; if i * 4 < o.len() { return Err(format!("{to} stands at {i} of {}", o.len())); } o.truncate(i); } while o.last().is_some_and(|s| s.starts_with(['G', 'B'])) { o.pop(); } Ok(o.join("\n") + "\n") }

pub fn clean(raw: &str, title: &str, author: &str) -> String {
    let lines = body(raw); let mut o: Vec<String> = vec![]; let mut bl = blocks(&lines);
    let mut wid: Vec<usize> = lines.iter().map(|s| wide(s.trim_end())).filter(|n| *n > 30).collect(); wid.sort_unstable(); let w = wid.get(wid.len() * 97 / 100).copied().unwrap_or(72).clamp(50, 110);
    let said: HashSet<String> = format!("{title} {author} {PLAIN}").split(|c: char| !c.is_alphanumeric()).map(|s| s.to_lowercase()).collect();
    // pictures that are not there, and what was said by those who made the file
    let mut k = 0; let mut pic = false; let mut note = false;
    bl.retain(|b| { k += 1; let t = b.l.join(" "); let u = t.trim_start(); if pic { if u.contains(']') { pic = false; } return false; } if note { if u.contains(']') { note = false; } return false; }
        if u.starts_with("[Illus") || u.starts_with("[illus") || u.starts_with("[Picture") || u.starts_with("[_Illus") || u.starts_with("{Illus") || u.starts_with("{Picture") { if !u.contains([']', '}']) { pic = true; } return false; }
        if u.trim() == "Enlarge" { return false; }
        if chaff(u, k < 14) { if u.starts_with('[') && !u.contains(']') { note = true; } return false; } true });
    // the list of contents is made anew when the pages are known
    let mut i = 0; while i < bl.len().min(400) { let h = bl[i].l[0].trim().trim_matches(|c: char| !c.is_alphabetic()).to_uppercase(); if bl[i].l.len() < 200 && (h.starts_with("CONTENTS") || h == "TABLE OF CONTENTS" || h.starts_with("LIST OF ILLUSTRATIONS") || h == "ILLUSTRATIONS" || h.starts_with("LIST OF CANTOS") || h.starts_with("LIST OF PLATES") || h.starts_with("LIST OF MAPS")) {
            let mut seen: HashSet<String> = HashSet::new(); let key = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase(); for l in &bl[i].l[1..] { seen.insert(key(l)); } let mut j = i + 1; let mut n = bl[i].l.len(); let mut found = false; let mut dup: Vec<bool> = vec![];
            while j < bl.len() && n < 900 { let b = &bl[j]; let first = key(b.l[0]); if !first.is_empty() && (seen.contains(&first) && b.l.len() < 4 && b.gap > 1 || seen.iter().any(|s| first.len() > 7 && names(b.l[0]) && s.starts_with(&first) && b.gap > 1)) { found = true; break; } if b.l.len() > 2 && b.l.len() < 60 && flows(&b.l, w) && !tabular(&b.l) && indent(b.l[1]) < 3 && b.l.iter().map(|l| wide(l)).sum::<usize>() / b.l.len() > w * 3 / 4 { found = true; let mut back = 0; while j > i + 1 && back < 5 && bl[j - 1].l.len() < 5 && bl[j - 1].gap > 0 && (dup[j - i - 2] || back < 1 || back < 3 && names(bl[j - 1].l[0])) { j -= 1; back += 1; } break; } dup.push(!first.is_empty() && seen.iter().any(|s| s.contains(&first))); for l in &b.l { seen.insert(key(l)); } n += b.l.len(); j += 1; }
            if found && j > i { bl.drain(i..j); continue; } } i += 1; }
    // the old title page
    let mut n = 0; while n < bl.len().min(16) { let b = &bl[n]; if numeral(b.l[0]) || names(b.l[0]) && b.l.len() < 5 && !b.l[0].to_uppercase().starts_with("BOOK OF") || b.l.len() > 14 || (b.l.len() > 2 && flows(&b.l, w) && !echoes(&b.l, &said)) { break; } if echoes(&b.l, &said) || b.l.iter().any(|l| { let u = l.to_lowercase(); u.contains("copyright") || u.contains("publishers") || u.contains("all rights") }) { bl.remove(n); } else { n += 1; } }
    // a book of verse or a play in verse: there a short line is a line
    let (mut all, mut metre) = (0, 0); for b in bl.iter().filter(|b| b.l.len() > 2) { all += 1; let caps = b.l[1..].iter().filter(|s| s.trim_start().trim_start_matches(['_', '"', '“', '\'', '‘', '(', '[']).chars().next().is_some_and(|c| c.is_uppercase())).count(); if caps * 10 >= (b.l.len() - 1) * 8 { metre += 1; } } let w = if metre * 5 > all * 2 { 110 } else { w };
    let count = |f: &dyn Fn(&str) -> bool| bl.iter().filter(|b| b.l.len() < 4 && f(b.l[0])).count(); let numbered = count(&|s| { let u = s.trim().to_uppercase(); ["CHAPTER", "CANTO", "STAVE", "LECTURE", "BOOK ", "ADVENTURE", "LETTER", "ACT "].iter().any(|h| u.starts_with(h)) }) < 4 && count(&|s| numeral(s) || s.trim().split_once('.').is_some_and(|(a, _)| numeral(a) && !a.contains(' '))) > 2;
    let last_chapter = |o: &Vec<String>| o.iter().rev().take_while(|l| !l.starts_with(['P', 'V', 'Q', 'T', 'N'])).any(|l| l.starts_with('C'));
    let big = { let mut v: Vec<usize> = bl.iter().map(|b| b.gap).collect(); v.sort_unstable(); v[(v.len() * 97 / 100).min(v.len().saturating_sub(1))].max(3) }; let _ = big;
    let mut foot = false; let mut verse_run = 0usize;
    for (bi, b) in bl.iter().enumerate() {
        let l = &b.l; let t0 = l[0].trim(); let all = l.iter().all(|s| s.chars().all(|c| " *-_.=~#+·—".contains(c)));
        if all { if !o.last().is_some_and(|s| s.starts_with('B')) && !last_chapter(&o) && bi > 0 { o.push("B".into()); } continue; }
        let lead = l.iter().map(|s| indent(s)).min().unwrap(); let longest = l.iter().map(|s| wide(s.trim())).max().unwrap();
        // notes at the foot
        if foot || t0.starts_with("[Footnote") || t0.starts_with("[*") || t0.starts_with("[Note") || (t0.starts_with('[') && t0[1..].split(']').next().is_some_and(|n| !n.is_empty() && n.len() < 5 && n.chars().all(|c| c.is_ascii_digit())) && l.len() > 0 && t0.contains("] ")) { let mut t = l.iter().map(|s| s.trim()).collect::<Vec<_>>().join(" "); if t0.starts_with("[Footnote") { foot = true; t = t.replacen("[Footnote ", "[", 1).replacen(": ", "] ", 1); if !t.contains("] ") { t = t.replacen("[Footnote: ", "", 1); } } if t.ends_with(']') { if foot { t.pop(); } foot = false; } o.push(format!("N{}", tidy(&t))); verse_run = 0; if o.len() > 4 && foot && o.iter().rev().take(40).all(|s| s.starts_with('N')) { foot = false; } continue; }
        // headings
        let short = l.len() <= 5 && longest < 66; let quiet = !t0.ends_with(',') && !t0.ends_with(';');
        let num = (l.len() == 1 || (l.len() < 4 && short && loud(l[1]))) && numeral(t0) || (numbered && short && l.len() < 3 && t0.split_once(". ").is_some_and(|(a, z)| numeral(a) && loud(z))); let scene = short && t0.to_uppercase().starts_with("SCENE") && t0.len() < 60; let named = short && quiet && names(t0); let shout = short && l.iter().all(|s| loud(s) || s.trim().len() < 3) && letters(t0) > 2 && b.gap > 1; let room = b.gap >= 3;
        if (named && b.gap > 1) || num || scene || shout || (short && room && l.len() < 3 && quiet && longest < 52 && !t0.starts_with(['"', '“', '\'', '_', '(', '[']) && !t0.ends_with('.') && t0.chars().next().is_some_and(|c| c.is_uppercase()) && bl.get(bi + 1).is_some_and(|n| n.gap > 0)) {
            let under = last_chapter(&o); let kind = if scene { if under { 'D' } else { 'S' } } else if num { if under { 'D' } else if numbered { 'C' } else { 'S' } } else if (named && !t0.to_uppercase().starts_with("FOOTNOTES")) || (room && !under && b.gap >= 3) { if under { 'D' } else { 'C' } } else if under { 'D' } else { 'S' };
            // "CHAPTER 1. Loomings." on one line, or its name on the next
            let mut first = true; for s in l { let s = tidy(s); let s = s.trim_matches('_').to_string(); if s.is_empty() { continue; } let mut two = None; if first && kind == 'C' && (names(&s) || num) { let cut = [". ", ".—", "—", ": ", " - "].iter().filter_map(|p| s.find(p).map(|i| (i, *p))).min_by_key(|q| q.0); if let Some((_, sep)) = cut { if let Some((a, z)) = s.split_once(sep) { let a1 = a.split_whitespace().last().unwrap_or(""); if a.split_whitespace().count() < 4 && (a.contains(' ') || num) && (numeral(a1) || loud(a1)) && letters(z) > 1 { two = Some((a.to_string(), z.to_string())); } } } }
                match two { Some((a, z)) => { o.push(format!("C{a}")); o.push(format!("D{}", z.trim())); } None => o.push(format!("{}{}", if first { kind } else { 'D' }, s)) } first = false; } verse_run = 0; continue; }
        if l.len() < 3 && o.last().is_some_and(|s| s.starts_with('C')) && loud(l[0]) && longest < 90 && !numeral(t0) { o.push(format!("D{}", tidy(&l.iter().map(|s| s.trim()).collect::<Vec<_>>().join(" ")))); continue; }
        if tabular(l) && !flows(l, w) { for s in l { let c = cells(s); if !c.is_empty() { o.push(format!("T{c}")); } } o.push("G".into()); verse_run = 0; continue; }
        // verse keeps its lines; prose does not
        let short_lines = l.iter().map(|s| wide(s)).sum::<usize>() < l.len() * w * 3 / 4;
        let prose = if l.len() == 1 { !(verse_run > 0 && longest < 56 && (lead > 0 || verse_run > 3)) } else { flows(l, w) || (l.len() == 2 && wide(l[0]) + 14 > w) };
        if prose { let t = tidy(&l.iter().map(|s| s.trim()).collect::<Vec<_>>().join("\n").replace("-\n", "-").replace('\n', " ")); let first = indent(l[0]); let rest = l.iter().skip(1).map(|s| indent(s)).min().unwrap_or(0); if !t.is_empty() { o.push(format!("{}{t}", if rest >= 2 && first >= 2 && l.len() > 1 && short_lines | (rest > 3) { 'Q' } else { 'P' })); } verse_run = 0; }
        else { let mut open = false; for s in l { let mut t = tidy(s); if open { t = format!("_{t}"); } let odd = s.matches('_').count() % 2 == 1; if odd { let r = s.trim(); if !open { t = tidy(&format!("{r}_")); } else { t = tidy(&format!("_{r}")); } open = !open; } else if open { t = tidy(&format!("_{}_", s.trim().replace('_', ""))); } if !t.is_empty() { o.push(format!("V{}{t}", (b'a' + (indent(s) - lead).min(24) as u8) as char)); } } if o.last().is_some_and(|s| !s.starts_with('G')) { o.push("G".into()); } verse_run += l.len(); }
    }
    // many short pieces (poems, letters) follow one another on the page: only a longer one begins a new page
    let mut part: Vec<(usize, usize)> = vec![]; for (i, s) in o.iter().enumerate() { if s.starts_with('C') { part.push((i, 0)); } else if let Some(p) = part.last_mut() { p.1 += s.len(); } }
    if part.len() > 24 && part.iter().map(|p| p.1).sum::<usize>() / part.len() < 1900 { for p in part { let u = o[p.0][1..].to_uppercase(); if p.1 < 4000 && !["BOOK", "PART", "VOLUME", "PREFACE", "INTRODUCTION"].iter().any(|k| u.starts_with(k)) { o[p.0].replace_range(0..1, "S"); } } }
    while o.last().is_some_and(|s| s.starts_with(['G', 'B'])) { o.pop(); }
    if let Some(l) = o.last_mut() { let u = l[1..].trim_matches(|c: char| !c.is_alphabetic()).to_uppercase(); if u == "THE END" || u == "FINIS" || u == "END" { l.replace_range(0..1, "S"); } }
    let mut s = o.join("\n"); s.push('\n'); s
}
