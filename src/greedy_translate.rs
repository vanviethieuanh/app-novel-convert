use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use fxhash::FxHashMap;
use regex::Regex;
use serde::Deserialize;
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

const SCORE_BASE: f64 = 10.0;

const DICT_SOURCES: &[(&str, f64)] = &[
    ("900_phonetic_PhienAm.jsonl", 0.1),
    ("002_plain_VietPhrase.jsonl", 0.8),
    ("005_plain_wiki.jsonl", 0.9),
    ("001_plain_Names.jsonl", 1.0),
];

const REGEX_SOURCE: &str = "003_regex_LuatNhan.jsonl";

#[derive(Deserialize)]
struct Entry {
    source: String,
    target: Value,
}

fn extract_target(value: &Value) -> String {
    match value {
        Value::String(s) => s.trim().to_string(),
        Value::Array(arr) => arr
            .first()
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn has_foreign_word(target: &str) -> bool {
    for word in target.split_whitespace() {
        if word.chars().any(|c| matches!(c, 'f' | 'F' | 'j' | 'J' | 'w' | 'W' | 'z' | 'Z')) {
            return true;
        }
        if word.contains('(') || word.contains(')') {
            return true;
        }
        if word.chars().any(|c| c.is_ascii_digit()) {
            return true;
        }
        let lower = word.to_lowercase();
        if let Some(pos) = lower.find('r') {
            if pos > 0 && !lower[..=pos].ends_with("tr") {
                return true;
            }
        }
    }
    false
}

fn clean_source(s: &str) -> String {
    s.trim_matches('\u{feff}').trim().to_string()
}

struct Node {
    children: FxHashMap<char, Box<Node>>,
    best: Option<(f64, String)>,
}

impl Node {
    fn new() -> Self {
        Node {
            children: FxHashMap::default(),
            best: None,
        }
    }
}

pub struct Translator {
    root: Node,
    regexes: Vec<(Regex, String)>,
}

impl Translator {
    pub fn new() -> Self {
        Translator {
            root: Node::new(),
            regexes: Vec::new(),
        }
    }

    pub fn load(dir: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut t = Translator::new();
        t.load_regex(dir)?;
        t.load_dicts(dir)?;
        Ok(t)
    }

    fn load_regex(&mut self, dir: &str) -> Result<(), Box<dyn std::error::Error>> {
        let path = Path::new(dir).join(REGEX_SOURCE);
        let file = File::open(&path)?;
        for line in BufReader::new(file).lines() {
            let line = line?.trim().to_string();
            if line.is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<Entry>(&line) {
                let target = extract_target(&entry.target).nfkc().collect::<String>();
                let pattern = entry.source.trim();
                if let Ok(re) = Regex::new(pattern) {
                    self.regexes.push((re, target));
                }
            }
        }
        Ok(())
    }

    fn load_dicts(&mut self, dir: &str) -> Result<(), Box<dyn std::error::Error>> {
        for (rel, weight) in DICT_SOURCES {
            let is_wiki = rel.contains("005");
            let path = Path::new(dir).join(rel);
            let file = File::open(&path)?;
            for line in BufReader::new(file).lines() {
                let line = line?;
                let trimmed = line.trim().to_string();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(entry) = serde_json::from_str::<Entry>(&trimmed) {
                    let source = clean_source(&entry.source);
                    if source.chars().count() == 1 && is_wiki {
                        continue;
                    }
                    let target = extract_target(&entry.target).nfkc().collect::<String>();
                    if !source.is_empty() && !target.is_empty() {
                        self.insert(&source, &target, *weight, is_wiki);
                    }
                }
            }
        }
        Ok(())
    }

    fn insert(&mut self, source: &str, target: &str, weight: f64, is_wiki: bool) {
        let len = source.chars().count();
        let score = weight * SCORE_BASE.powi(len as i32);

        let mut node = &mut self.root;
        for ch in source.chars() {
            node = node
                .children
                .entry(ch)
                .or_insert_with(|| Box::new(Node::new()));
        }

        let replace = match &node.best {
            Some((best_score, _)) => score > *best_score,
            None => true,
        };
        if replace {
            if is_wiki && node.best.is_some() && has_foreign_word(target) {
                return;
            }
            node.best = Some((score, target.to_string()));
        }
    }

    fn apply_regex(&self, text: &str) -> String {
        let mut result = text.to_string();
        for (re, replacement) in &self.regexes {
            result = re.replace_all(&result, replacement.as_str()).to_string();
        }
        result
    }

    fn greedy(&self, text: &str) -> String {
        let cs: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len());
        let mut i = 0;
        let mut prev_match = false;
        while i < cs.len() {
            let mut node = &self.root;
            let mut best_len = 0usize;
            let mut best_target: Option<&str> = None;

            let mut offset = 0;
            while i + offset < cs.len() {
                let j = i + offset;
                match node.children.get(&cs[j]) {
                    Some(child) => {
                        node = child;
                        offset += 1;
                        if let Some((_, ref t)) = node.best {
                            best_len = offset;
                            best_target = Some(t);
                        }
                    }
                    None => break,
                }
            }

            match best_target {
                Some(t) => {
                    if prev_match {
                        out.push(' ');
                    }
                    out.push_str(t);
                    prev_match = true;
                    i += best_len;
                }
                None => {
                    if prev_match && cs[i].is_ascii_alphanumeric() {
                        out.push(' ');
                    }
                    out.push(cs[i]);
                    prev_match = false;
                    if matches!(cs[i], '.' | ',' | '!' | '?' | '、') && i + 1 < cs.len() && cs[i + 1].is_alphanumeric() {
                        out.push(' ');
                    }
                    i += 1;
                }
            }
        }
        out
    }

    pub fn translate(&self, text: &str) -> String {
        let text = text.nfkc().collect::<String>();
        self.greedy(&self.apply_regex(&text))
    }
}
