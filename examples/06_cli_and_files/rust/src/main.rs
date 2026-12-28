use std::env;
use std::fs;
use std::io::{self, Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

pub fn count_stats(text: &str) -> Stats {
    Stats {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        bytes: text.len(),
    }
}

pub fn format_stats(label: &str, s: Stats) -> String {
    format!("{}: {} lines, {} words, {} bytes", label, s.lines, s.words, s.bytes)
}

pub fn run_with_io<R: Read, W: Write>(
    args: &[String],
    mut stdin: R,
    mut stdout: W,
) -> io::Result<()> {
    let (label, content) = if let Some(path) = args.first() {
        (path.as_str(), fs::read_to_string(path)?)
    } else {
        let mut buf = String::new();
        stdin.read_to_string(&mut buf)?;
        ("stdin", buf)
    };
    let line = format_stats(label, count_stats(&content));
    writeln!(stdout, "{line}")
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    run_with_io(&args, io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_count_stats() {
        let s = count_stats("hello world\nfrom rust and blood\n");
        assert_eq!(s, Stats { lines: 2, words: 6, bytes: 32 });
    }

    #[test]
    fn test_stdin_mode() {
        let mut out = Vec::new();
        run_with_io(&[], Cursor::new("one two\nthree\n"), &mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "stdin: 2 lines, 3 words, 14 bytes\n"
        );
    }

    #[test]
    fn test_file_mode() {
        let tmp = std::env::temp_dir().join("rust_to_blood_wc_test.txt");
        fs::write(&tmp, "alpha beta\ngamma\n").unwrap();
        let path = tmp.to_string_lossy().to_string();
        let mut out = Vec::new();
        run_with_io(&[path.clone()], Cursor::new(""), &mut out).unwrap();
        let _ = fs::remove_file(&tmp);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!("{path}: 2 lines, 3 words, 17 bytes\n")
        );
    }
}
