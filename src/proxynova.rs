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
/// Certificate verification stays on (the original disabled it). No `-f`, so an
/// HTTP 4xx still returns its body; `-w` appends the status on its own line, so
/// a rejected query reads as a clear message instead of a bare curl failure.
pub fn argv(curl: &str, keyword: &str, proxy: Option<&str>) -> Vec<String> {
    let mut v = vec![
        curl.to_string(),
        "-sS".into(),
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
        "-w".into(),
        "\\n%{http_code}".into(),
    ];
    if let Some(p) = proxy {
        v.push("-x".into());
        v.push(p.to_string());
    }
    v.push("https://api.proxynova.com/comb".into());
    v
}

/// The response split into the HTTP status and the body before it. A `0`
/// status means no status line was found (an older reply, or a test stub).
pub struct Reply {
    pub status: u16,
    pub body: String,
}

pub fn split(buf: &str) -> Reply {
    let trimmed = buf.trim_end_matches(['\n', '\r', ' ']);
    if let Some((body, last)) = trimmed.rsplit_once('\n')
        && let Ok(status) = last.trim().parse::<u16>()
    {
        return Reply {
            status,
            body: body.to_string(),
        };
    }
    // The whole thing may be just the status line, or a body with no status.
    match trimmed.trim().parse::<u16>() {
        Ok(status) => Reply {
            status,
            body: String::new(),
        },
        Err(_) => Reply {
            status: 0,
            body: trimmed.to_string(),
        },
    }
}

/// A human message from an error body, if it carries one.
pub fn error_message(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body.trim()).ok()?;
    for key in ["error", "message", "detail", "reason"] {
        if let Some(s) = v.get(key).and_then(|x| x.as_str()) {
            return Some(s.to_string());
        }
    }
    None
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

    #[test]
    fn asks_curl_for_the_status_without_dash_f() {
        let v = argv("curl", "x", None);
        assert!(v.windows(2).any(|w| w == ["-w", "\\n%{http_code}"]));
        assert!(!v.iter().any(|a| a == "-f" || a == "-fsS"));
    }

    #[test]
    fn splits_status_from_body() {
        let r = split("{\"error\":\"too short\"}\n400");
        assert_eq!(r.status, 400);
        assert_eq!(r.body, "{\"error\":\"too short\"}");
        assert_eq!(error_message(&r.body).as_deref(), Some("too short"));
    }

    #[test]
    fn no_status_line_reads_as_zero() {
        // A stub that prints only the JSON, no -w line.
        let r = split("{\"count\":1,\"lines\":[\"a:b\"]}");
        assert_eq!(r.status, 0);
        assert_eq!(parse(&r.body, 20).unwrap().len(), 1);
    }
}
