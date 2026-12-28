/// ZigZag encoding maps signed integers to unsigned integers so small negative
/// numbers have small unsigned representations (used in varints / protobuf).
pub fn zigzag_encode(n: i64) -> u64 {
    ((n << 1) ^ (n >> 63)) as u64
}

pub fn zigzag_decode(z: u64) -> i64 {
    ((z >> 1) as i64) ^ (-((z & 1) as i64))
}

/// Simple run-length encoder/decoder for ASCII lowercase strings.
pub fn rle_encode(input: &[u8]) -> Vec<(u8, usize)> {
    let mut out: Vec<(u8, usize)> = Vec::new();
    for &b in input {
        if let Some(last) = out.last_mut()
            && last.0 == b
        {
            last.1 += 1;
        } else {
            out.push((b, 1));
        }
    }
    out
}

pub fn rle_decode(runs: &[(u8, usize)]) -> Vec<u8> {
    let mut out = Vec::new();
    for &(b, count) in runs {
        for _ in 0..count {
            out.push(b);
        }
    }
    out
}

fn main() {
    println!("zigzag(-1) = {}", zigzag_encode(-1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn unit_zigzag_known_values() {
        assert_eq!(zigzag_encode(0), 0);
        assert_eq!(zigzag_encode(-1), 1);
        assert_eq!(zigzag_encode(1), 2);
        assert_eq!(zigzag_encode(-2), 3);
    }

    proptest! {
        #[test]
        fn prop_zigzag_round_trip(n in any::<i64>()) {
            prop_assert_eq!(zigzag_decode(zigzag_encode(n)), n);
        }

        #[test]
        fn prop_rle_round_trip(data in prop::collection::vec(0u8..8u8, 0..64)) {
            let encoded = rle_encode(&data);
            prop_assert_eq!(rle_decode(&encoded), data);
        }
    }
}
