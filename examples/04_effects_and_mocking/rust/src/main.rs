use std::collections::HashMap;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

/// In Rust, making Clock and FileSystem mockable typically requires
/// defining traits and threading generic parameters (or trait objects) through business logic.
pub trait Clock {
    fn now_secs(&self) -> u64;
}

pub trait FileStore {
    fn write_text(&mut self, path: &str, content: &str) -> io::Result<()>;
    fn read_text(&self, path: &str) -> io::Result<String>;
}

pub struct SystemClock;
impl Clock for SystemClock {
    fn now_secs(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

pub struct RealFs;
impl FileStore for RealFs {
    fn write_text(&mut self, path: &str, content: &str) -> io::Result<()> {
        std::fs::write(path, content)
    }
    fn read_text(&self, path: &str) -> io::Result<String> {
        std::fs::read_to_string(path)
    }
}

/// Business logic must accept `&C` and `&mut F` everywhere.
pub fn write_audit_entry<C: Clock, F: FileStore>(
    clock: &C,
    fs: &mut F,
    path: &str,
    message: &str,
) -> io::Result<String> {
    let line = format!("[{}] {}", clock.now_secs(), message);
    fs.write_text(path, &line)?;
    Ok(line)
}

fn main() {
    let clock = SystemClock;
    let mut fs = RealFs;
    let tmp = std::env::temp_dir().join("rust_to_blood_audit.log");
    let path = tmp.to_string_lossy().to_string();
    let entry = write_audit_entry(&clock, &mut fs, &path, "started").unwrap();
    println!("wrote: {entry}");
    let _ = std::fs::remove_file(&tmp);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeClock(u64);
    impl Clock for FakeClock {
        fn now_secs(&self) -> u64 {
            self.0
        }
    }

    #[derive(Default)]
    struct MemFs {
        files: HashMap<String, String>,
    }

    impl FileStore for MemFs {
        fn write_text(&mut self, path: &str, content: &str) -> io::Result<()> {
            self.files.insert(path.to_string(), content.to_string());
            Ok(())
        }
        fn read_text(&self, path: &str) -> io::Result<String> {
            self.files
                .get(path)
                .cloned()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, path))
        }
    }

    #[test]
    fn test_audit_entry_with_mocks() {
        let clock = FakeClock(1_700_000_000);
        let mut fs = MemFs::default();
        let entry = write_audit_entry(&clock, &mut fs, "/var/log/audit.log", "deploy").unwrap();
        assert_eq!(entry, "[1700000000] deploy");
        assert_eq!(
            fs.read_text("/var/log/audit.log").unwrap(),
            "[1700000000] deploy"
        );
    }
}
