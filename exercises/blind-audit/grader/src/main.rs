//! Blind-audit grader.
//!
//!     cargo run -p grader -- findings.toml
//!     cargo run -p grader -- findings.toml --reveal
//!
//! Reads `findings.toml` (one `[[finding]]` per thing you believe is a bug)
//! and `answer-key.toml` (salted SHA-256 hashes, never plaintext), then
//! prints a score. Each accepted finding is +1; each false positive is -1.
//! Missed bugs are NOT printed unless you pass `--reveal`; students use the
//! plain run so they cannot read the answers off their score delta.
//!
//! The key stores `sha256(salt NUL target NUL function NUL class)` for every
//! planted bug, padded with random decoys so all targets have the same number
//! of entries. A decoy is not the hash of any (function, class) pair, so it can
//! never be accepted. Reading the key tells you nothing at a glance; it is not
//! a secret (the salt is in it), just a speed bump against casual peeking.
//!
//! The key deliberately carries no `functions` list: the grader reads the
//! public function names from each target's `src/lib.rs`, then recomputes the
//! hash space (public functions x the fixed class list) to find the planted
//! pairs. The plain run prints no denominator, because a real bug count is
//! exactly what a blind audit withholds. `--reveal` (instructor mode) prints
//! the planted pairs and the missed total.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sha2::{Digest, Sha256};

/// The fixed list of bug classes, matching guide 04 Part 1. A finding must
/// name one of these exactly; anything else is rejected as malformed.
pub const CLASSES: [&str; 16] = [
    "missing_signer",
    "missing_owner",
    "type_cosplay",
    "missing_relationship",
    "pda_seed_collision",
    "arbitrary_cpi",
    "reinitialization",
    "revival",
    "duplicate_accounts",
    "integer_overflow",
    "rent_drain",
    "sysvar_spoofing",
    "oracle_manipulation",
    "token2022_extension",
    "upgrade_authority",
    "rust_panic_compute",
];

fn hash(salt: &str, target: &str, function: &str, class: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt.as_bytes());
    h.update([0u8]);
    h.update(target.as_bytes());
    h.update([0u8]);
    h.update(function.as_bytes());
    h.update([0u8]);
    h.update(class.as_bytes());
    hex::encode(h.finalize())
}

// ---- a tiny, strict TOML subset -------------------------------------------

#[derive(Debug, Default)]
struct TargetKey {
    name: String,
    hashes: Vec<String>,
}

#[derive(Debug, Default)]
struct AnswerKey {
    salt: String,
    targets: BTreeMap<String, TargetKey>,
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Parse `key = value` where value is a quoted string, an integer, or an
/// array of quoted strings. Returns the key and a raw value for later.
fn split_kv(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim(), v.trim()))
}

fn parse_string_array(v: &str) -> Vec<String> {
    let inner = v.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_string(v: &str) -> String {
    v.trim().trim_matches('"').to_string()
}

fn parse_answer_key(text: &str) -> Result<AnswerKey, String> {
    let mut key = AnswerKey::default();
    let mut current: Option<TargetKey> = None;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[target]]" {
            if let Some(t) = current.take() {
                key.targets.insert(t.name.clone(), t);
            }
            current = Some(TargetKey::default());
            continue;
        }
        let (k, v) = split_kv(line).ok_or_else(|| format!("cannot parse line: {raw}"))?;
        match k {
            "version" => {}
            "salt" => key.salt = parse_string(v),
            "name" => current.as_mut().ok_or("name outside [[target]]")?.name = parse_string(v),
            "hashes" => {
                current.as_mut().ok_or("hashes outside [[target]]")?.hashes = parse_string_array(v)
            }
            other => return Err(format!("unknown key `{other}`")),
        }
    }
    if let Some(t) = current.take() {
        key.targets.insert(t.name.clone(), t);
    }
    if key.salt.is_empty() {
        return Err("answer key has no salt".into());
    }
    Ok(key)
}

#[derive(Debug)]
struct Finding {
    target: String,
    function: String,
    class: String,
    impact: String,
}

fn parse_findings(text: &str) -> Result<Vec<Finding>, String> {
    let mut out = Vec::new();
    let mut cur: Option<Finding> = None;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[finding]]" {
            if let Some(f) = cur.take() {
                out.push(f);
            }
            cur = Some(Finding {
                target: String::new(),
                function: String::new(),
                class: String::new(),
                impact: String::new(),
            });
            continue;
        }
        let (k, v) = split_kv(line).ok_or_else(|| format!("cannot parse line: {raw}"))?;
        let f = cur.as_mut().ok_or("key outside [[finding]]")?;
        match k {
            "target" => f.target = parse_string(v),
            "function" => f.function = parse_string(v),
            "class" => f.class = parse_string(v),
            "impact" => f.impact = parse_string(v),
            other => return Err(format!("unknown key `{other}`")),
        }
    }
    if let Some(f) = cur.take() {
        out.push(f);
    }
    Ok(out)
}

// ---- reading the public source -------------------------------------------

/// Public function names in a target's `src/lib.rs`. They are already in the
/// public source; the answer key no longer lists them. Only the names matter
/// here, never which of them carries a bug.
fn source_functions(target: &str) -> Result<Vec<String>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(target)
        .join("src")
        .join("lib.rs");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read target source {}: {e}", path.display()))?;
    let mut names: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        let Some(rest) = line.strip_prefix("pub fn ") else {
            continue;
        };
        let name = rest
            .split(|c: char| c == '(' || c.is_whitespace())
            .next()
            .unwrap_or("");
        if !name.is_empty() && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    if names.is_empty() {
        return Err(format!("no `pub fn` names found in {}", path.display()));
    }
    Ok(names)
}

/// The real (function, class) pairs for one target, found by recomputing the
/// hash space. Decoys are random digests and never match.
fn planted_pairs(
    key: &AnswerKey,
    name: &str,
    target: &TargetKey,
    functions: &[String],
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for function in functions {
        for class in CLASSES {
            if target
                .hashes
                .contains(&hash(&key.salt, name, function, class))
            {
                out.push((function.clone(), class.to_string()));
            }
        }
    }
    out
}

// ---- grading --------------------------------------------------------------

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let findings_path: PathBuf = match args.next() {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("usage: cargo run -p grader -- <findings.toml> [--reveal]");
            return ExitCode::from(2);
        }
    };
    let reveal = args.any(|a| a == "--reveal");

    let key_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../answer-key.toml");
    let key = match std::fs::read_to_string(&key_path) {
        Ok(t) => match parse_answer_key(&t) {
            Ok(k) => k,
            Err(e) => {
                eprintln!("answer key {} is broken: {e}", key_path.display());
                return ExitCode::from(2);
            }
        },
        Err(e) => {
            eprintln!("cannot read answer key {}: {e}", key_path.display());
            return ExitCode::from(2);
        }
    };

    let findings_text = match std::fs::read_to_string(&findings_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("cannot read {}: {e}", findings_path.display());
            return ExitCode::from(2);
        }
    };
    let findings = match parse_findings(&findings_text) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{} is malformed: {e}", findings_path.display());
            return ExitCode::from(2);
        }
    };

    // Resolve each target's public function names from its source, and the
    // real planted pairs from the salted key. This is also the only way to
    // know the maximum score, which the plain output deliberately omits.
    let mut functions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut planted: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut max: i64 = 0;
    for (name, target) in &key.targets {
        let fns = match source_functions(name) {
            Ok(f) => f,
            Err(e) => return fail(&e),
        };
        let pairs = planted_pairs(&key, name, target, &fns);
        max += pairs.len() as i64;
        functions.insert(name.clone(), fns);
        planted.insert(name.clone(), pairs);
    }

    // Validate every finding before scoring, so a typo is an error, not a
    // silent false positive.
    for f in &findings {
        if !key.targets.contains_key(&f.target) {
            return fail(&format!(
                "unknown target `{}` (known: {})",
                f.target,
                join_keys(&key)
            ));
        }
        let target_functions = functions.get(&f.target).expect("resolved above");
        if !target_functions.contains(&f.function) {
            return fail(&format!(
                "target `{}` has no function `{}` (public functions: {})",
                f.target,
                f.function,
                target_functions.join(", ")
            ));
        }
        if !CLASSES.contains(&f.class.as_str()) {
            return fail(&format!(
                "unknown class `{}`; pick one of the fixed list:\n  {}",
                f.class,
                CLASSES.join(", ")
            ));
        }
        if f.impact.trim().is_empty() {
            return fail(&format!(
                "finding {}/{} has an empty impact; write one sentence",
                f.target, f.function
            ));
        }
    }

    let mut score: i64 = 0;
    let mut seen: BTreeSet<(String, String, String)> = BTreeSet::new();
    let mut accepted = 0i64;
    let mut false_positives: Vec<(String, String)> = Vec::new();
    let mut duplicates = 0;

    for f in &findings {
        let id = (f.target.clone(), f.function.clone(), f.class.clone());
        if !seen.insert(id) {
            duplicates += 1;
            continue;
        }
        let want = hash(&key.salt, &f.target, &f.function, &f.class);
        let is_true = key
            .targets
            .get(&f.target)
            .map(|t| t.hashes.contains(&want))
            .unwrap_or(false);
        if is_true {
            accepted += 1;
            score += 1;
        } else {
            false_positives.push((f.function.clone(), f.class.clone()));
            score -= 1;
        }
    }

    println!("Blind audit: {}", findings_path.display());
    println!("  accepted findings : {accepted}");
    println!("  false positives   : {}", false_positives.len());
    if duplicates > 0 {
        println!("  duplicate entries : {duplicates} (ignored)");
    }
    // No denominator: the real bug count is exactly what a blind audit hides.
    println!("  score             : {score}");

    for (fn_, c) in &false_positives {
        println!("    - not a planted bug: {fn_} / {c}");
    }

    if reveal {
        println!("\n--reveal (do not share this output with a student):");
        for (name, pairs) in &planted {
            if pairs.is_empty() {
                println!("  {name}: no planted bugs");
            } else {
                let list: Vec<String> = pairs
                    .iter()
                    .map(|(fn_, c)| format!("{fn_} / {c}"))
                    .collect();
                println!("  {name}: {} bug(s): {}", pairs.len(), list.join("; "));
            }
        }
        let missed = max - accepted;
        println!("  total planted     : {max}");
        println!("  missed (total)    : {missed}");
    }

    if score == max && false_positives.is_empty() {
        println!("\nPerfect: every planted bug found, no false positives.");
    }
    ExitCode::SUCCESS
}

fn join_keys(key: &AnswerKey) -> String {
    key.targets.keys().cloned().collect::<Vec<_>>().join(", ")
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("error: {msg}");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hash_sign_inside_a_string_is_not_a_comment() {
        let text = "[[finding]] # one\nimpact = \"#1 risk: anyone can drain it\" # note\n";
        let findings = parse_findings(text).unwrap();
        assert_eq!(findings[0].impact, "#1 risk: anyone can drain it");
    }
}
