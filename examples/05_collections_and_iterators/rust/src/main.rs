use std::collections::HashMap;

pub fn sum_even_squares(nums: &[i64]) -> i64 {
    nums.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}

pub fn count_tags(tags: &[&str]) -> HashMap<String, u64> {
    let mut counts = HashMap::new();
    for &tag in tags {
        *counts.entry(tag.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn top_scores(mut scores: Vec<u64>, n: usize) -> Vec<u64> {
    scores.sort_unstable_by(|a, b| b.cmp(a));
    scores.truncate(n);
    scores
}

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];
    println!("sum_even_squares = {}", sum_even_squares(&nums));
    let top = top_scores(vec![15, 92, 40, 88, 7], 3);
    println!("top 3 = {:?}", top);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline() {
        assert_eq!(sum_even_squares(&[1, 2, 3, 4, 5, 6]), 4 + 16 + 36);
    }

    #[test]
    fn test_word_counts() {
        let counts = count_tags(&["rust", "blood", "rust", "effects", "blood", "rust"]);
        assert_eq!(counts.get("rust"), Some(&3));
        assert_eq!(counts.get("blood"), Some(&2));
        assert_eq!(counts.get("effects"), Some(&1));
    }

    #[test]
    fn test_top_scores() {
        assert_eq!(top_scores(vec![15, 92, 40, 88, 7], 3), vec![92, 88, 40]);
    }
}
