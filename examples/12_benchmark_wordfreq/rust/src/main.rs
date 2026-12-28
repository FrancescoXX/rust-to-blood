use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordCount {
    pub word: String,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub total_words: u64,
    pub unique_words: usize,
    pub top: Vec<WordCount>,
}

#[inline]
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub fn count_words(data: &[u8], top_n: usize) -> Summary {
    let mut counts: HashMap<&[u8], u64> = HashMap::with_capacity(4096);
    let mut total_words: u64 = 0;
    let mut i = 0;
    let n = data.len();

    while i < n {
        while i < n && !is_word_byte(data[i]) {
            i += 1;
        }
        let start = i;
        while i < n && is_word_byte(data[i]) {
            i += 1;
        }
        if i > start {
            total_words += 1;
            *counts.entry(&data[start..i]).or_insert(0) += 1;
        }
    }

    let unique_words = counts.len();
    let mut items: Vec<WordCount> = counts
        .into_iter()
        .map(|(k, v)| WordCount {
            word: String::from_utf8_lossy(k).into_owned(),
            count: v,
        })
        .collect();

    items.sort_unstable_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
    items.truncate(top_n);

    Summary {
        total_words,
        unique_words,
        top: items,
    }
}

fn main() {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: wordfreq <file>");
        process::exit(2);
    };
    let data = fs::read(&path).unwrap_or_else(|e| {
        eprintln!("failed to read {path}: {e}");
        process::exit(1);
    });
    let summary = count_words(&data, 5);
    print!("words={} unique={}", summary.total_words, summary.unique_words);
    for wc in &summary.top {
        print!(" {}:{}", wc.word, wc.count);
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wordfreq_counts_and_tiebreak() {
        let text = b"blood rust blood systems rust blood fast zero_cost systems";
        let s = count_words(text, 3);
        assert_eq!(s.total_words, 9);
        assert_eq!(s.unique_words, 5);
        assert_eq!(
            s.top,
            vec![
                WordCount { word: "blood".into(), count: 3 },
                WordCount { word: "rust".into(), count: 2 },
                WordCount { word: "systems".into(), count: 2 },
            ]
        );
    }
}
