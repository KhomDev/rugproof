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
//! planted bug. Reading the key file reveals nothing: to check an answer the
//! grader recomputes that hash and compares. With `--reveal` the grader
//! reconstructs the missed (function, class) pairs by enumerating the fixed
//! class list, which is how an instructor reviews a submission.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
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
    functions: Vec<String>,
    hashes: Vec<String>,
}

#[derive(Debug, Default)]
struct AnswerKey {
    salt: String,
    targets: BTreeMap<String, TargetKey>,
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(i) => &line[..i],
        None => line,
    }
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
            "functions" => {
                current
                    .as_mut()
                    .ok_or("functions outside [[target]]")?
                    .functions = parse_string_array(v)
            }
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

    // Validate every finding before scoring, so a typo is an error, not a
    // silent false positive.
    for f in &findings {
        let t = key
            .targets
            .get(&f.target)
            .ok_or_else(|| format!("unknown target `{}` (known: {})", f.target, join_keys(&key)));
        let t = match t {
            Ok(t) => t,
            Err(e) => return fail(&e),
        };
        if !t.functions.contains(&f.function) {
            return fail(&format!(
                "target `{}` has no function `{}` (known: {})",
                f.target,
                f.function,
                t.functions.join(", ")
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

    let max: i64 = key.targets.values().map(|t| t.hashes.len() as i64).sum();

    println!("Blind audit: {}", findings_path.display());
    println!("  accepted findings : {accepted}");
    println!("  false positives   : {}", false_positives.len());
    if duplicates > 0 {
        println!("  duplicate entries : {duplicates} (ignored)");
    }
    println!("  score             : {score} / {max}");

    for (fn_, c) in &false_positives {
        println!("    - not a planted bug: {fn_} / {c}");
    }

    if reveal {
        println!("\n--reveal (do not share this output with a student):");
        for (name, t) in &key.targets {
            let mut planted = Vec::new();
            for fn_ in &t.functions {
                for c in CLASSES {
                    if t.hashes.contains(&hash(&key.salt, name, fn_, c)) {
                        planted.push(format!("{fn_} / {c}"));
                    }
                }
            }
            if planted.is_empty() {
                println!("  {name}: no bugs (a correct submission is empty here)");
            } else {
                println!("  {name}: {} bug(s): {}", planted.len(), planted.join("; "));
            }
        }
        let missed = max - accepted;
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
