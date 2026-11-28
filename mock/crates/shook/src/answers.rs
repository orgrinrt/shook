//! What only the process can answer a row's `when`: a variable's value, and a
//! shell command's exit in the manifest's directory.

use std::ffi::{CStr, CString};

use notko::{Maybe, Outcome};
use renki_config::Answers;
use renki_manifest::{Host, Unix};

/// The process's environment, taken once, as text.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    vars: Vec<(String, String)>,
}

impl Environment {
    /// Every variable of the process whose name and value are text.
    pub fn of_process() -> Self {
        Environment {
            vars: std::env::vars_os()
                .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
                .collect(),
        }
    }

    /// The answers over these variables, a shell running in `dir`.
    pub fn answers<'v>(&'v self, dir: &'v CStr) -> ProcessAnswers<'v> {
        ProcessAnswers {
            env: self,
            dir,
        }
    }
}

/// `renki_config::Answers` over the process: a variable from the
/// environment taken when the binary started, and a shell's exit through the
/// manifest reader's host, `/bin/sh` run in the manifest's directory.
#[derive(Debug, Clone, Copy)]
pub struct ProcessAnswers<'v> {
    env: &'v Environment,
    dir: &'v CStr,
}

impl<'v> Answers<'v> for ProcessAnswers<'v> {
    fn var(&self, name: &str) -> Maybe<&'v str> {
        let env: &'v Environment = self.env;
        match env.vars.iter().find(|(k, _)| k == name) {
            Some((_, v)) => Maybe::Is(v.as_str()),
            None => Maybe::Isnt,
        }
    }

    fn exit(&self, command: &str) -> Maybe<i32> {
        let Ok(command) = CString::new(command) else {
            return Maybe::Isnt;
        };
        match Unix::shell(self.dir, &command) {
            Outcome::Ok(code) => code,
            Outcome::Err(_) => Maybe::Isnt,
        }
    }
}
