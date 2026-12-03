//! The ProxyNova COMB lookup: build a curl command, parse its JSON.
//!
//! The endpoint answers one GET with `{ "count": N, "lines": ["u:p", ...] }`.
//! curl does the TLS; the SDK forbids threads and the stdlib can't speak
//! HTTPS, so every app on this OS shells out to curl the same way.

use crate::model::Record;

/// The curl binary. Tests point `LEEK_CURL` at a stand-in that prints canned
/// JSON, as the OS swaps `passwd`/`unix_chkpwd` in its own test scripts.
pub fn curl_bin() -> String {
    std::env::var("LEEK_CURL").unwrap_or_else(|_| "curl".into())
}

/// The argv for the lookup. `-G` with `--data-urlencode` encodes the keyword
/// into the query string (the original pasted it raw, mangling `&`, `#`, `+`).
/// Certificate verification stays on (the original disabled it).
pub fn argv(curl: &str, keyword: &str, proxy: Option<&str>) -> Vec<String> {
    let mut v = vec![
        curl.to_string(),
        "-fsS".into(),
        "-G".into(),
        "--proto".into(),
        "=https".into(),
        "--proto-redir".into(),
        "=https".into(),
        "--max-time".into(),
        "30".into(),
        "-A".into(),
        "curl".into(),
        "--data-urlencode".into(),
        format!("query={keyword}"),
    ];
    if let Some(p) = proxy {
        v.push("-x".into());
        v.push(p.to_string());
    }
    v.push("https://api.proxynova.com/comb".into());
    v
}

/// The first `limit` records from a response body.
pub fn parse(body: &str, limit: usize) -> Result<Vec<Record>, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let lines = v
        .get("lines")
        .and_then(|l| l.as_array())
        .ok_or("no lines in response")?;
    Ok(lines
        .iter()
        .filter_map(|l| l.as_str())
        .take(limit)
        .map(Record::parse)
        .collect())
}

/// The total the server reports it holds, for the "found N" note.
pub fn count(body: &str) -> Option<u64> {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()?
        .get("count")?
        .as_u64()
}

/// curl exit codes that mean the network, not the data, is the problem.
pub fn is_offline(code: i32) -> bool {
    matches!(code, 6 | 7 | 28 | 35 | 56)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_the_keyword_and_keeps_tls() {
        let v = argv("curl", "a&b.com", None);
        assert!(v.contains(&"query=a&b.com".to_string()));
        assert!(v.contains(&"=https".to_string()));
        assert!(v.iter().all(|a| a != "-k" && a != "--insecure"));
    }

    #[test]
    fn adds_a_proxy_when_set() {
        let v = argv("curl", "x", Some("http://host:8080"));
        assert!(v.windows(2).any(|w| w == ["-x", "http://host:8080"]));
    }

    #[test]
    fn parses_lines_and_count() {
        let body = r#"{"count": 2, "lines": ["a@x.com:pw", "b@x.com:p:w"]}"#;
        let rs = parse(body, 20).unwrap();
        assert_eq!(rs.len(), 2);
        assert_eq!(rs[1].pass, "p:w");
        assert_eq!(count(body), Some(2));
    }

    #[test]
    fn honours_the_limit() {
        let body = r#"{"count": 9, "lines": ["1:a","2:b","3:c"]}"#;
        assert_eq!(parse(body, 2).unwrap().len(), 2);
    }
}
