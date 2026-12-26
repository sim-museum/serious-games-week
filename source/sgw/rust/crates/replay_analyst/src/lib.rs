// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod cache;
pub mod check;
pub mod culture;
pub mod facts;
pub mod prompt;

use iq_llm::{Backend, Client, Config, LlmError};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct PlainError {
    pub message: String,
    pub hint: Option<String>,
}
impl PlainError {
    pub fn new(m: impl Into<String>) -> Self {
        PlainError { message: m.into(), hint: None }
    }
    pub fn with_hint(mut self, h: impl Into<String>) -> Self {
        self.hint = Some(h.into());
        self
    }
}
impl std::fmt::Display for PlainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.hint {
            Some(h) => write!(f, "{} {}", self.message, h),
            None => write!(f, "{}", self.message),
        }
    }
}
impl std::error::Error for PlainError {}

pub const SETTINGS_HINT: &str = "Open the week menu, Global settings, AI analysis, to choose Online, Local or None.";

pub trait Llm {
    fn ask(&self, system: &str, prompt: &str, schema: &Value) -> Result<Value, LlmError>;
    fn writer(&self) -> String;
    fn model_id(&self) -> String;
    fn plain_error(&self, e: &LlmError) -> String;
    fn prompt_budget(&self) -> usize;
}

pub struct IqLlm {
    cfg: Config,
    client: Client,
}
impl IqLlm {
    pub fn from_settings() -> IqLlm {
        let cfg = Config::load();
        IqLlm { client: Client::new(cfg.clone()), cfg }
    }
}
impl Llm for IqLlm {
    fn ask(&self, system: &str, prompt: &str, schema: &Value) -> Result<Value, LlmError> {
        let mut r = iq_llm::Request::new(prompt, schema.clone()).with_system(system);
        r.max_retries = 0;
        self.client.ask_json(&r)
    }
    fn writer(&self) -> String {
        self.client.writer()
    }
    fn model_id(&self) -> String {
        match self.cfg.backend {
            Backend::Online => format!("online:{}", iq_llm::online::MODEL),
            Backend::Local => format!("local:{}", self.cfg.model.clone().or_else(|| self.client.status().chosen_model).unwrap_or_default()),
            Backend::None => "none".into(),
        }
    }
    fn plain_error(&self, e: &LlmError) -> String {
        match (self.cfg.backend, e) {
            (Backend::Online, LlmError::NoKey) => "Online analysis needs an API key; none is set on this PC.".into(),
            (Backend::Online, LlmError::KeyRejected) => "The online model did not accept the key.".into(),
            _ => self.cfg.plain_error(e),
        }
    }
    fn prompt_budget(&self) -> usize {
        self.cfg.prompt_char_budget()
    }
}

#[derive(Default)]
pub struct Options {
    pub data_dir: Option<PathBuf>,
    pub cache_base: Option<PathBuf>,
    pub force: bool,
    pub keep_unsupported: bool,
    pub llm: Option<Box<dyn Llm>>,
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub doc: Value,
    pub cached: bool,
    pub cache_path: Option<PathBuf>,
}
impl Analysis {
    pub fn analysis(&self) -> &Value {
        &self.doc["analysis"]
    }
    pub fn check(&self) -> &Value {
        &self.doc["check"]
    }
    pub fn text(&self) -> String {
        to_text(&self.doc)
    }
}

pub const BOOK_TOPIC: &str = "flight";
pub const DATA_ENV: &str = "REPLAY_ANALYST_DATA";

pub fn data_dir() -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    data_dir_with(&|k| std::env::var(k).ok(), exe.as_deref())
}

pub fn data_dir_with(env: &dyn Fn(&str) -> Option<String>, exe_dir: Option<&Path>) -> PathBuf {
    if let Some(d) = env(DATA_ENV).filter(|v| !v.is_empty()) {
        return PathBuf::from(d);
    }
    iq_books::data_dir_with(BOOK_TOPIC, env, exe_dir)
}

pub fn read_data(dir: &Path) -> Result<iq_books::Book, PlainError> {
    iq_books::Book::load(BOOK_TOPIC, dir).ok_or_else(|| {
        let fw = dir.join("framework.md");
        PlainError::new("The air-combat analysis framework file is missing, so no analysis can be written.").with_hint(format!(
            "Expected {} (the books go in data/books/flight next to the program; set {} to the books folder or {DATA_ENV} to this folder).",
            fw.display(),
            iq_books::DIR_ENV
        ))
    })
}

fn parse_facts(facts_json: &str) -> Result<Value, PlainError> {
    let v: Value = serde_json::from_str(facts_json).map_err(|_| PlainError::new("The facts file is not valid JSON."))?;
    facts::validate(&v).map_err(PlainError::new)?;
    Ok(v)
}

pub fn analyze(facts_json: &str, options: &Options) -> Result<Analysis, PlainError> {
    let facts = parse_facts(facts_json)?;
    let dir = options.data_dir.clone().unwrap_or_else(data_dir);
    let book = read_data(&dir)?;
    let (framework, reference_md, culture_md) = (&book.framework, &book.reference, &book.culture);
    let real;
    let llm: &dyn Llm = match &options.llm {
        Some(l) => l.as_ref(),
        None => {
            real = IqLlm::from_settings();
            &real
        }
    };
    let model_id = llm.model_id();
    let key = cache::key_with_reference(&facts, framework, reference_md, culture_md, prompt::PROMPT_VERSION, &model_id);
    let cache_path = options.cache_base.as_ref().map(|b| cache::path(b, &key));
    if let (Some(p), false) = (&cache_path, options.force) {
        if let Some(doc) = cache::load(p) {
            return Ok(Analysis { doc, cached: true, cache_path });
        }
    }
    let used_dir = options.cache_base.as_ref().and_then(|b| b.parent().map(Path::to_path_buf)).filter(|d| !d.as_os_str().is_empty()).or_else(|| options.cache_base.as_ref().map(|_| PathBuf::from(".")));
    let recent = used_dir.as_deref().map(culture::load_used).unwrap_or_default();
    let reference_chars = iq_books::chars_for_tokens(prompt::REFERENCE_CAP_TOKENS);
    let parts = prompt::build_with_reference(&facts, framework, reference_md, Some(culture_md), &recent, llm.prompt_budget(), reference_chars);

    let fail = |e: &LlmError| PlainError::new(llm.plain_error(e)).with_hint(SETTINGS_HINT);
    let mut prompt_text = parts.user.clone();
    let mut attempts = 0;
    let mut answer: Option<Value> = None;
    let mut problem = String::new();
    while attempts < 2 && answer.is_none() {
        attempts += 1;
        match llm.ask(&parts.system, &prompt_text, &parts.schema) {
            Ok(v) => match iq_llm::json::validate(&v, &parts.schema).and_then(|_| prompt::extra_validate(&v)) {
                Ok(()) => answer = Some(v),
                Err(e) => problem = e,
            },
            Err(LlmError::Invalid { reason, .. }) => problem = reason,
            Err(e) => return Err(fail(&e)),
        }
        if answer.is_none() {
            prompt_text = format!("{}\n\nYour previous answer was rejected: {problem}. Reply again with ONLY the corrected JSON object.", parts.user);
        }
    }
    let mut analysis = answer.ok_or_else(|| {
        PlainError::new("The model gave no usable answer in the expected form, even after a second try.").with_hint(SETTINGS_HINT)
    })?;

    let chosen_text: String = {
        let entries = culture::parse(culture_md);
        entries.iter().filter(|e| parts.culture_used.contains(&e.name)).map(|e| e.text.as_str()).collect::<Vec<_>>().join("\n")
    };
    let check = check::run(&mut analysis, &facts, &chosen_text, !options.keep_unsupported);
    let doc = json!({
        "schema": 1,
        "prompt_version": prompt::PROMPT_VERSION,
        "written_by": llm.writer(),
        "model": model_id,
        "hash": key,
        "recording": facts.get("recording").cloned().unwrap_or(Value::Null),
        "culture_used": parts.culture_used,
        "reference_sections": parts.sections,
        "prompt_cut": parts.cut,
        "attempts": attempts,
        "analysis": analysis,
        "check": check,
    });
    let mut written = None;
    if let Some(p) = &cache_path {
        if cache::store(p, &doc).is_ok() {
            written = Some(p.clone());
            if let Some(d) = &used_dir {
                let _ = culture::record_used(d, &parts.culture_used);
            }
        }
    }
    Ok(Analysis { doc, cached: false, cache_path: written })
}

fn s<'a>(v: &'a Value, p: &str) -> &'a str {
    v.pointer(p).and_then(|x| x.as_str()).unwrap_or("")
}
fn list(v: &Value, p: &str) -> Vec<String> {
    v.pointer(p).and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

pub fn to_text(doc: &Value) -> String {
    let a = &doc["analysis"];
    let mut o = String::new();
    let file = s(doc, "/recording/file");
    o.push_str(&format!("FIGHT ANALYSIS{}\n\n", if file.is_empty() { String::new() } else { format!(": {file}") }));
    o.push_str(&format!("WHAT HAPPENED\n{}\n\n", s(a, "/what_happened")));
    o.push_str("THE DECISIVE MOMENT\n");
    let phase = s(a, "/decisive_moment/phase_id");
    o.push_str(&format!("{}{}\n", s(a, "/decisive_moment/moment"), if phase.is_empty() { String::new() } else { format!(" [{phase}]") }));
    o.push_str(&format!("First real error: {}\n", s(a, "/decisive_moment/first_error")));
    for (i, c) in list(a, "/decisive_moment/cause_chain").iter().enumerate() {
        o.push_str(&format!("  {}. {c}\n", i + 1));
    }
    o.push_str(&format!("Root cause: {}\n\n", s(a, "/decisive_moment/root_cause")));
    o.push_str("WHAT EACH SIDE DID WELL\n");
    for side in a.get("did_well").and_then(|d| d.as_array()).map(|x| x.as_slice()).unwrap_or(&[]) {
        o.push_str(&format!("{}:\n", s(side, "/side")));
        for p in list(side, "/points") {
            o.push_str(&format!("  - {p}\n"));
        }
    }
    o.push_str("\nTHREE THINGS TO PRACTISE\n");
    for (i, p) in list(a, "/practise").iter().enumerate() {
        o.push_str(&format!("  {}. {p}\n", i + 1));
    }
    o.push_str(&format!("\n{}\n", s(a, "/closing/remark")));
    let refs = list(a, "/closing/references");
    if !refs.is_empty() {
        o.push_str(&format!("(reference: {})\n", refs.join("; ")));
    }
    o.push_str(&format!("\nWHAT THE RECORDING CANNOT TELL US\n{}\n\n", s(a, "/cannot_tell")));
    let c = &doc["check"];
    let mut sents: Vec<&str> =
        c.get("unsupported").and_then(|u| u.as_array()).map(|u| u.iter().filter_map(|x| x["sentence"].as_str()).collect()).unwrap_or_default();
    sents.sort();
    sents.dedup();
    let n = sents.len();
    match s(c, "/status") {
        "ok" => o.push_str("Check: every number, time and aircraft named above appears in the recording's facts.\n"),
        "stripped" => o.push_str(&format!("Check: {n} statement(s) with details not found in the facts were removed.\n")),
        "flagged" => o.push_str(&format!("Check: {n} statement(s) contain details not found in the facts; read them with care.\n")),
        _ => {}
    }
    o.push_str(&format!("written by: {}\n", s(doc, "/written_by")));
    o
}
