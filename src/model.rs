//! One leaked record: a login and its password.

/// A `user:password` line, split once on the first colon so a password that
/// itself holds a colon survives (the Python original dropped those).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub user: String,
    pub pass: String,
    pub raw: String,
}

impl Record {
    pub fn parse(line: &str) -> Record {
        let raw = line.trim_end_matches(['\r', '\n']).to_string();
        match raw.split_once(':') {
            Some((u, p)) => Record {
                user: u.to_string(),
                pass: p.to_string(),
                raw,
            },
            None => Record {
                user: raw.clone(),
                pass: String::new(),
                raw,
            },
        }
    }

    /// What the row shows on the left.
    pub fn label(&self) -> &str {
        if self.user.is_empty() { &self.raw } else { &self.user }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_the_first_colon() {
        let r = Record::parse("bob@example.com:p4ss:word");
        assert_eq!(r.user, "bob@example.com");
        assert_eq!(r.pass, "p4ss:word");
    }

    #[test]
    fn keeps_an_empty_password() {
        let r = Record::parse("carol@example.com:");
        assert_eq!(r.user, "carol@example.com");
        assert_eq!(r.pass, "");
    }

    #[test]
    fn a_line_with_no_colon_is_all_user() {
        let r = Record::parse("justauser");
        assert_eq!(r.user, "justauser");
        assert_eq!(r.pass, "");
    }
}
