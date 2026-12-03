//! Searching a local combo file.
//!
//! A combo list can be gigabytes. Reading it in the page would stall the loop
//! and blow the memory budget, so grep does the scan as a job: `-m` stops it
//! at the limit, and each hit arrives as one `JobEvent::Line`.

/// The argv for a case-insensitive fixed-string search, capped at `limit`
/// hits. The keyword goes after `-e` so one starting with `-` is not read as
/// a flag, and `--` ends the options before the path.
pub fn argv(keyword: &str, path: &str, limit: usize) -> Vec<String> {
    vec![
        "grep".into(),
        "-i".into(),
        "-F".into(),
        "-m".into(),
        limit.to_string(),
        "-e".into(),
        keyword.to_string(),
        "--".into(),
        path.to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_and_guards_the_keyword() {
        let v = argv("-admin", "/tmp/combo.txt", 50);
        assert!(v.windows(2).any(|w| w == ["-m", "50"]));
        assert!(v.windows(2).any(|w| w == ["-e", "-admin"]));
        assert_eq!(v.last().unwrap(), "/tmp/combo.txt");
    }
}
