//! Local high-score table stored as a tab-separated file in the XDG data dir.

use std::path::PathBuf;

pub const MAX_SCORES: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    pub score: i64,
    pub rank: String,
}

pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("street-ledger").join("scores.tsv"))
}

pub fn parse(text: &str) -> Vec<Score> {
    let mut v: Vec<Score> = text
        .lines()
        .filter_map(|l| {
            let (s, r) = l.split_once('\t')?;
            Some(Score { score: s.trim().parse().ok()?, rank: r.trim().to_string() })
        })
        .collect();
    v.sort_by_key(|s| std::cmp::Reverse(s.score));
    v.truncate(MAX_SCORES);
    v
}

pub fn load() -> Vec<Score> {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse(&t))
        .unwrap_or_default()
}

/// Insert a score; returns the updated table and the 0-based position if it made the list.
pub fn record(score: Score) -> (Vec<Score>, Option<usize>) {
    let mut table = load();
    let pos = table.iter().position(|s| score.score > s.score).unwrap_or(table.len());
    if pos >= MAX_SCORES {
        return (table, None);
    }
    table.insert(pos, score);
    table.truncate(MAX_SCORES);
    if let Some(p) = path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body: String = table.iter().map(|s| format!("{}\t{}\n", s.score, s.rank)).collect();
        let _ = std::fs::write(p, body);
    }
    (table, Some(pos))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sorts_and_skips_junk() {
        let t = parse("100\tDealer\ngarbage\n5000\tBoss\n");
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].score, 5000);
    }
}
