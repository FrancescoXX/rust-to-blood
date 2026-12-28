use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// Scoped threads allow borrowing local state (`&AtomicU64`) safely across threads.
pub fn count_primes_scoped(ranges: &[(u64, u64)]) -> u64 {
    let total = AtomicU64::new(0);
    thread::scope(|s| {
        for &(start, end) in ranges {
            let total = &total;
            s.spawn(move || {
                let mut local = 0u64;
                for n in start..end {
                    if is_prime(n) {
                        local += 1;
                    }
                }
                total.fetch_add(local, Ordering::Relaxed);
            });
        }
    });
    total.into_inner()
}

/// Producer/consumer pipeline over an MPSC channel inside `thread::scope`.
pub fn channel_sum(values: &[u64]) -> u64 {
    let (tx, rx) = mpsc::channel();
    thread::scope(|s| {
        s.spawn(move || {
            for &v in values {
                tx.send(v * 2).unwrap();
            }
        });
        rx.iter().sum()
    })
}

fn main() {
    let ranges = [(2, 500), (500, 1000)];
    println!("primes in 2..1000 = {}", count_primes_scoped(&ranges));
    println!("channel_sum = {}", channel_sum(&[1, 2, 3, 4, 5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scoped_prime_count() {
        let ranges = [(2, 250), (250, 500), (500, 750), (750, 1000)];
        assert_eq!(count_primes_scoped(&ranges), 168);
    }

    #[test]
    fn test_channel_sum() {
        assert_eq!(channel_sum(&[10, 20, 30, 40]), 200);
    }
}
