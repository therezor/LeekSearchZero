//! The LeekSearch page: a keyword search over ProxyNova COMB or a local combo
//! file, then a scrolling list of hits you can reveal, copy or export.

use gh0st_app::prelude::*;
use gh0st_app::{Pick, PickSpec};
use std::path::{Path, PathBuf};

use crate::local;
use crate::model::Record;
use crate::proxynova;

const SOURCE: u32 = 1;
const REVEAL: u32 = 2;
const COPY: u32 = 3;
const EXPORT: u32 = 4;
const COUNT: u32 = 5;
const PROXY: u32 = 6;

const D_COUNT: u32 = 10;
const D_PROXY: u32 = 11;

/// ProxyNova rejects shorter queries, so stop them before the request.
const MIN_QUERY: usize = 3;

const K_SOURCE: &str = "leeksearch.source";
const K_LIMIT: &str = "leeksearch.limit";
const K_REVEAL: &str = "leeksearch.reveal";
const K_PROXY: &str = "leeksearch.proxy";

/// Where the hits come from.
enum Source {
    ProxyNova,
    Local(PathBuf),
}

/// What the empty screen says, and whether a lookup is running.
#[derive(PartialEq)]
enum Phase {
    Idle,
    Searching,
    Offline,
    Error,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Proxy,
    Local,
}

/// A running lookup: its job, and for ProxyNova the response as it arrives.
struct Run {
    job: Job,
    kind: Kind,
    buf: String,
}

pub struct Home {
    search: Search,
    list: List,
    results: Vec<Record>,
    source: Source,
    limit: usize,
    reveal: bool,
    proxy: Option<String>,
    phase: Phase,
    run: Option<Run>,
    open_pick: Option<Pick>,
    save_pick: Option<Pick>,
}

impl Home {
    pub fn new() -> Home {
        Home {
            search: Search::new(),
            list: List::new(),
            results: Vec::new(),
            source: Source::ProxyNova,
            limit: 20,
            reveal: true,
            proxy: None,
            phase: Phase::Idle,
            run: None,
            open_pick: None,
            save_pick: None,
        }
    }

    /// Starts a lookup. Returns false, keeping the search field open, when the
    /// query is empty or too short for the source to accept.
    fn run_search(&mut self, query: &str, cx: &mut Cx) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return false;
        }
        // ProxyNova rejects very short queries. Say so instead of firing a
        // request that comes back as an HTTP error.
        if matches!(self.source, Source::ProxyNova) && q.chars().count() < MIN_QUERY {
            cx.toast_tone(Tone::Warning, &format!("Type at least {MIN_QUERY} characters"));
            return false;
        }
        self.results.clear();
        self.list.select(0);
        let (argv, kind) = match &self.source {
            Source::ProxyNova => (
                proxynova::argv(&proxynova::curl_bin(), q, self.proxy.as_deref()),
                Kind::Proxy,
            ),
            Source::Local(path) => (
                local::argv(q, &path.to_string_lossy(), self.limit),
                Kind::Local,
            ),
        };
        let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
        let job = cx.spawn(&refs);
        self.run = Some(Run {
            job,
            kind,
            buf: String::new(),
        });
        self.phase = Phase::Searching;
        cx.busy("Searching…");
        true
    }

    fn finish_proxy(&mut self, buf: &str, code: Option<i32>, cx: &mut Cx) {
        match code {
            Some(0) => self.read_reply(buf, cx),
            Some(c) if proxynova::is_offline(c) => {
                self.phase = Phase::Offline;
                cx.toast_tone(Tone::Warning, "Offline");
            }
            Some(c) => {
                self.phase = Phase::Error;
                cx.toast_tone(Tone::Critical, &format!("Network error ({c})"));
            }
            None => {
                self.phase = Phase::Error;
                cx.toast_tone(Tone::Critical, "curl could not run");
            }
        }
        cx.redraw();
    }

    fn read_reply(&mut self, buf: &str, cx: &mut Cx) {
        let reply = proxynova::split(buf);
        // status 0 means no status line (a test stub); treat it like 200.
        if reply.status == 200 || reply.status == 0 {
            let body = if reply.status == 200 { &reply.body } else { buf };
            match proxynova::parse(body, self.limit) {
                Ok(rs) => {
                    self.results = rs;
                    self.phase = Phase::Idle;
                    match proxynova::count(body) {
                        Some(n) if !self.results.is_empty() => cx.toast(&format!("Found {n}")),
                        _ if self.results.is_empty() => cx.toast("No leaks found"),
                        _ => {}
                    }
                }
                Err(_) => {
                    self.phase = Phase::Error;
                    cx.toast_tone(Tone::Critical, "Unexpected response");
                }
            }
            return;
        }
        self.phase = Phase::Error;
        let msg = proxynova::error_message(&reply.body)
            .map(|m| format!("ProxyNova: {m}"))
            .unwrap_or_else(|| match reply.status {
                400 | 422 => "Query too short or invalid".to_string(),
                429 => "Too many requests. Wait a moment.".to_string(),
                500..=599 => format!("ProxyNova is down ({})", reply.status),
                s => format!("ProxyNova error {s}"),
            });
        cx.toast_tone(Tone::Critical, &msg);
    }

    fn finish_local(&mut self, code: Option<i32>, cx: &mut Cx) {
        match code {
            // grep: 0 found, 1 no match, 2 error.
            Some(0) | Some(1) => {
                self.phase = Phase::Idle;
                if self.results.is_empty() {
                    cx.toast("No leaks found");
                }
            }
            _ => {
                self.phase = Phase::Error;
                cx.toast_tone(Tone::Critical, "Could not read the file");
            }
        }
        cx.redraw();
    }

    fn flip_source(&mut self, cx: &mut Cx) {
        match self.source {
            Source::ProxyNova => {
                let spec = PickSpec::open()
                    .filter("Combo list", &["text/*"])
                    .filter("All files", &["*"]);
                self.open_pick = Some(cx.pick(spec));
            }
            Source::Local(_) => {
                self.source = Source::ProxyNova;
                cx.settings().set_str(K_SOURCE, "proxynova");
                cx.toast("Source: ProxyNova");
            }
        }
    }

    fn copy_row(&mut self, i: usize, cx: &mut Cx) {
        if let Some(r) = self.results.get(i)
            && cx.copy(r.raw.as_bytes())
        {
            cx.toast("Copied");
        }
    }

    fn export(&mut self, cx: &mut Cx) {
        if self.results.is_empty() {
            cx.toast("Nothing to export");
            return;
        }
        self.save_pick = Some(cx.pick(PickSpec::save("leaks.txt")));
    }

    fn write_export(&mut self, path: &Path, cx: &mut Cx) {
        let body: String = self.results.iter().map(|r| format!("{}\n", r.raw)).collect();
        match std::fs::write(path, body) {
            Ok(()) => cx.toast(&format!("Saved {} lines", self.results.len())),
            Err(e) => cx.toast_tone(Tone::Critical, &format!("Save failed: {e}")),
        }
    }
}

impl Default for Home {
    fn default() -> Home {
        Home::new()
    }
}

impl Page for Home {
    fn title(&self) -> &str {
        "LeekSearch"
    }

    fn icon(&self) -> &str {
        "search"
    }

    fn about(&self) -> &str {
        "Search breach data for leaked credentials. ProxyNova COMB or a local combo file."
    }

    fn start(&mut self, cx: &mut Cx) {
        let s = cx.settings();
        self.limit = s.get_int(K_LIMIT).unwrap_or(20).clamp(1, 500) as usize;
        self.reveal = s.get_bool(K_REVEAL).unwrap_or(true);
        self.proxy = s.get_str(K_PROXY).map(str::to_string);
        self.source = match s.get_str(K_SOURCE) {
            Some(v) if v != "proxynova" && !v.is_empty() => Source::Local(PathBuf::from(v)),
            _ => Source::ProxyNova,
        };
    }

    fn bars(&self) -> Bars {
        Bars::top()
            .chip(6, Chip::new("search", "Search"))
            .search(&self.search)
    }

    fn typing(&self) -> bool {
        self.search.active()
    }

    fn back(&mut self, _: &mut Cx) -> bool {
        !self.search.cancel()
    }

    fn commands(&self, c: &mut Commands) {
        let src = match &self.source {
            Source::ProxyNova => "ProxyNova",
            Source::Local(_) => "Local file",
        };
        c.add(Command::choice(SOURCE, "Source", src).keys("d"));
        c.add(Command::toggle(REVEAL, "Show passwords", self.reveal).keys("v"));
        c.add(Command::action(COPY, "Copy line").keys("c"));
        c.add(Command::action(EXPORT, "Export…").keys("e").opens());
        c.add(Command::action(COUNT, "Max results").keys("n").opens());
        c.add(Command::action(PROXY, "Proxy…").keys("p").opens());
    }

    fn command(&mut self, id: u32, _: Step, cx: &mut Cx) {
        match id {
            SOURCE => self.flip_source(cx),
            REVEAL => {
                self.reveal = !self.reveal;
                cx.settings().set_bool(K_REVEAL, self.reveal);
            }
            COPY => self.copy_row(self.list.selected(), cx),
            EXPORT => self.export(cx),
            COUNT => {
                let d = Dialog::text("Max results", "20")
                    .value(&self.limit.to_string())
                    .yes("set");
                cx.ask(D_COUNT, d);
            }
            PROXY => {
                let d = Dialog::text("HTTP proxy", "http://host:port")
                    .value(self.proxy.as_deref().unwrap_or(""))
                    .yes("set");
                cx.ask(D_PROXY, d);
            }
            _ => {}
        }
    }

    fn answer(&mut self, id: u32, answer: Answer, cx: &mut Cx) {
        let Answer::Yes(text) = answer else { return };
        match id {
            D_COUNT => {
                if let Ok(n) = text.trim().parse::<usize>() {
                    self.limit = n.clamp(1, 500);
                    cx.settings().set_int(K_LIMIT, self.limit as i64);
                }
            }
            D_PROXY => {
                let t = text.trim();
                if t.is_empty() {
                    self.proxy = None;
                    cx.settings().remove(K_PROXY);
                } else {
                    self.proxy = Some(t.to_string());
                    cx.settings().set_str(K_PROXY, t);
                }
            }
            _ => {}
        }
    }

    fn picked(&mut self, pick: Pick, paths: Option<Vec<PathBuf>>, cx: &mut Cx) {
        let path = paths.and_then(|mut v| v.pop());
        if self.open_pick == Some(pick) {
            self.open_pick = None;
            if let Some(p) = path {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                cx.settings().set_str(K_SOURCE, &p.to_string_lossy());
                self.source = Source::Local(p);
                cx.toast(&format!("Source: {name}"));
            }
        } else if self.save_pick == Some(pick) {
            self.save_pick = None;
            if let Some(p) = path {
                self.write_export(&p, cx);
            }
        }
    }

    fn key(&mut self, key: Key, cx: &mut Cx) {
        if !self.search.active() && matches!(key, Key::Soft(6) | Key::Char('s')) {
            self.search.start();
            return;
        }
        match self.search.key(key) {
            Some(Edit::Submit) => {
                let q = self.search.query().to_string();
                // Keep the field open on a rejected query so they can fix it.
                if self.run_search(&q, cx) {
                    self.search.cancel();
                }
                return;
            }
            Some(Edit::Changed) => return,
            Some(_) => return,
            None => {}
        }
        if let Some(Action::Open(i)) = self.list.key(key) {
            if self.results.is_empty() {
                self.search.start(); // the "Search" row opens the field
            } else {
                self.copy_row(i, cx);
            }
        }
    }

    fn job(&mut self, job: Job, event: JobEvent, cx: &mut Cx) {
        let Some(run) = &self.run else { return };
        if run.job != job {
            return;
        }
        let kind = run.kind;
        match event {
            JobEvent::Line(line) => match kind {
                Kind::Proxy => {
                    if let Some(r) = self.run.as_mut() {
                        r.buf.push_str(&line);
                        r.buf.push('\n');
                    }
                }
                Kind::Local => {
                    if self.results.len() < self.limit {
                        self.results.push(Record::parse(&line));
                        cx.redraw();
                    }
                }
            },
            JobEvent::Done(code) => {
                cx.idle();
                let buf = self.run.take().map(|r| r.buf).unwrap_or_default();
                match kind {
                    Kind::Proxy => self.finish_proxy(&buf, code, cx),
                    Kind::Local => self.finish_local(code, cx),
                }
            }
            _ => {}
        }
    }

    fn draw(&self, ui: &mut Ui) {
        if self.results.is_empty() {
            let note = match self.phase {
                Phase::Searching => "Searching…",
                Phase::Offline => "Offline. Check the connection and try again.",
                Phase::Error => "Something went wrong. Try again.",
                Phase::Idle => match &self.source {
                    Source::ProxyNova => "A user, domain or email",
                    Source::Local(_) => "A keyword in the combo file",
                },
            };
            ui.list(
                &self.list,
                &[Row::link("Search").icon("search").note(note)],
            );
            return;
        }
        // Email on top, password underneath. Shown by default; a bullet line
        // stands in when hidden, and a dash when the record has no password.
        let shown: Vec<(&str, String)> = self
            .results
            .iter()
            .map(|r| {
                let pass = if !self.reveal {
                    "• • • • • •".to_string()
                } else if r.pass.is_empty() {
                    "—".to_string()
                } else {
                    r.pass.clone()
                };
                (r.label(), pass)
            })
            .collect();
        let rows: Vec<Row> = shown
            .iter()
            .map(|(label, pass)| Row::text(label).icon("user").note(pass))
            .collect();
        ui.list(&self.list, &rows);
    }
}
