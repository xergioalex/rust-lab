//! Reads the settings of a small server. Every way to fail has a name.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    NoEquals { line: usize },
    UnknownKey { line: usize, key: String },
    NotANumber { line: usize, cause: ParseIntError },
    OutOfRange { line: usize, value: u32, max: u32 },
    Missing { key: &'static str },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoEquals { line } => write!(f, "line {line}: I expected \"key = value\""),
            Self::UnknownKey { line, key } => write!(f, "line {line}: I do not know \"{key}\""),
            Self::NotANumber { line, .. } => write!(f, "line {line}: that is not a number"),
            Self::OutOfRange { line, value, max } => {
                write!(f, "line {line}: {value} is above the limit of {max}")
            }
            Self::Missing { key } => write!(f, "\"{key}\" is missing"),
        }
    }
}

/// An error can point at the error that caused it.
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NotANumber { cause, .. } => Some(cause),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub port: u32,
    pub workers: u32,
}

pub fn parse(text: &str) -> Result<Config, ConfigError> {
    let (mut port, mut workers) = (None, None);
    for (i, content) in text.lines().enumerate() {
        let line = i + 1;
        if content.trim().is_empty() {
            continue;
        }
        let (key, value) = content
            .split_once('=')
            .ok_or(ConfigError::NoEquals { line })?;
        let (slot, max) = match key.trim() {
            "port" => (&mut port, 65_535),
            "workers" => (&mut workers, 64),
            other => {
                return Err(ConfigError::UnknownKey {
                    line,
                    key: other.to_string(),
                });
            }
        };
        let value = value
            .trim()
            .parse::<u32>()
            .map_err(|cause| ConfigError::NotANumber { line, cause })?;
        if value > max {
            return Err(ConfigError::OutOfRange { line, value, max });
        }
        *slot = Some(value);
    }
    Ok(Config {
        port: port.ok_or(ConfigError::Missing { key: "port" })?,
        workers: workers.ok_or(ConfigError::Missing { key: "workers" })?,
    })
}

pub fn report(text: &str) -> String {
    match parse(text) {
        Ok(config) => format!(
            "ok\n{} workers on port {}\n{config:?}",
            config.workers, config.port
        ),
        Err(error) => {
            let cause = error.source().map(|c| format!("\n{c}")).unwrap_or_default();
            format!("error\n{error}\n{error:?}{cause}")
        }
    }
}

labkit::text_demo!(report);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_good_settings() {
        assert_eq!(
            parse("port = 80\n\nworkers = 4"),
            Ok(Config {
                port: 80,
                workers: 4
            })
        );
    }

    #[test]
    fn says_which_failure_and_where() {
        assert_eq!(
            parse("port = 80"),
            Err(ConfigError::Missing { key: "workers" })
        );
        assert_eq!(parse("port 80"), Err(ConfigError::NoEquals { line: 1 }));
        assert!(matches!(
            parse("port = 80\nworkers = 99"),
            Err(ConfigError::OutOfRange { line: 2, .. })
        ));
    }

    #[test]
    fn keeps_the_original_cause() {
        let error = parse("port = many").unwrap_err();
        assert_eq!(
            error.source().unwrap().to_string(),
            "invalid digit found in string"
        );
    }
}
