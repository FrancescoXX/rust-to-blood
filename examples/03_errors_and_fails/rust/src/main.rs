use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    EmptyInput,
    InvalidNumber(String),
    OutOfRange { value: i64, min: i64, max: i64 },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::EmptyInput => write!(f, "empty input"),
            ConfigError::InvalidNumber(s) => write!(f, "invalid number: {s}"),
            ConfigError::OutOfRange { value, min, max } => {
                write!(f, "{value} out of range [{min}, {max}]")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

pub fn parse_port(raw: &str) -> Result<u16, ConfigError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    let n: i64 = trimmed
        .parse()
        .map_err(|_| ConfigError::InvalidNumber(trimmed.to_string()))?;
    if !(1..=65535).contains(&n) {
        return Err(ConfigError::OutOfRange {
            value: n,
            min: 1,
            max: 65535,
        });
    }
    Ok(n as u16)
}

pub fn port_or_default(raw: &str, fallback: u16) -> u16 {
    parse_port(raw).unwrap_or(fallback)
}

fn main() {
    match parse_port("8080") {
        Ok(p) => println!("port={p}"),
        Err(e) => eprintln!("error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_port() {
        assert_eq!(parse_port(" 8080 "), Ok(8080));
    }

    #[test]
    fn test_error_variants() {
        assert_eq!(parse_port("   "), Err(ConfigError::EmptyInput));
        assert_eq!(
            parse_port("abc"),
            Err(ConfigError::InvalidNumber("abc".into()))
        );
        assert_eq!(
            parse_port("70000"),
            Err(ConfigError::OutOfRange {
                value: 70000,
                min: 1,
                max: 65535
            })
        );
    }

    #[test]
    fn test_fallback() {
        assert_eq!(port_or_default("bad", 3000), 3000);
        assert_eq!(port_or_default("443", 3000), 443);
    }
}
