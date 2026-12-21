//! An allowlist of complete productions, including unreachable branches. Hooks
//! are straight-line: locals, comparisons, integer sums and returned literals.
//! No call sites, loops, external names or unknown context fields.
//!
//! ```text
//! module := "return" (hook | "{" name "=" hook {"," name "=" hook} [","] "}")
//! hook   := "function" "(" "ctx" ")" block "end"
//! block  := {"local" name "=" test | "if" test "then" block
//!            {"elseif" test "then" block} ["else" block] "end"} ["return" value]
//! test   := side [op side] {("and" | "or") side [op side]}
//! side   := word | term {("+" | "-" | "*" | "%") term}
//! value  := word | ["-"] term {...} | "{" [[name "="] value {"," ...} [","]] "}"
//! ```
use crate::luau_host::{Input, Script};
use serde_json::Value;

const MAX_TOKENS: usize = 4096;
const MAX_BLOCKS: u8 = 8;
const MAX_TABLES: u8 = 3;
const RESERVED: [&str; 23] = [
    "and", "break", "continue", "ctx", "do", "else", "elseif", "end", "false", "for", "function",
    "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

type Check<T = ()> = Result<T, String>;
type Token<'a> = (usize, &'a str);

fn word_len(text: &str) -> usize {
    text.bytes()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
        .count()
}

fn lex(source: &str) -> Check<Vec<Token<'_>>> {
    if source.len() > 65_536 || source.contains(['\0', '\r']) {
        return Err("not plain text of at most 64 KiB with LF line ends".into());
    }
    if !source.starts_with("--!strict\n") {
        return Err("line 1: expected `--!strict`".into());
    }
    let mut tokens = Vec::new();
    for (line, body) in (1..).zip(source.lines()).skip(1) {
        let mut rest = body.trim();
        // Block comments and directives stay errors, so this lexer and the real
        // one can never disagree about where code resumes.
        while !rest.is_empty()
            && (!rest.starts_with("--") || rest.starts_with("--[") || rest.starts_with("--!"))
        {
            let len = match word_len(rest) {
                0 if rest.starts_with('"') => {
                    let inner = word_len(&rest[1..]);
                    if inner == 0 || !rest[1 + inner..].starts_with('"') {
                        return Err(format!("line {line}: strings hold one plain word"));
                    }
                    inner + 2
                }
                0 if ["==", "~=", ">=", "<="].iter().any(|t| rest.starts_with(t)) => 2,
                0 if rest.as_bytes()[0].is_ascii_punctuation() => 1,
                0 => return Err(format!("line {line}: only ASCII is allowed in code")),
                n => n,
            };
            let (token, next) = rest.split_at(len);
            tokens.push((line, token));
            if tokens.len() > MAX_TOKENS {
                return Err(format!("line {line}: script is too long"));
            }
            rest = next.trim_start();
        }
    }
    Ok(tokens)
}

/// One side of a comparison, remembered so literals can be checked against it.
enum Side<'a> {
    Field(&'a str),
    Word(&'a str),
    Other,
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    /// Any valid input of the current hook, used to look up fields and words.
    sample: Input,
    locals: Vec<&'a str>,
    blocks: u8,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        self.tokens.first().map_or("", |t| t.1)
    }

    fn fail<T>(&self, reason: &str) -> Check<T> {
        Err(match self.tokens.first() {
            Some((line, token)) => format!("line {line}: `{token}` {reason}"),
            None => format!("end of file {reason}"),
        })
    }

    fn next(&mut self) -> &'a str {
        let token = self.peek();
        self.tokens = self.tokens.get(1..).unwrap_or_default();
        token
    }

    fn take(&mut self, word: &str) -> bool {
        let found = self.peek() == word;
        if found {
            self.next();
        }
        found
    }

    fn require(&mut self, word: &str) -> Check {
        if self.take(word) {
            return Ok(());
        }
        self.fail(&format!("found where `{word}` was expected"))
    }

    fn name(&mut self) -> Check<&'a str> {
        let token = self.peek();
        let named = token.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        if !named || RESERVED.contains(&token) {
            return self.fail("is not a permitted name here");
        }
        Ok(self.next())
    }

    fn word(&mut self) -> Option<&'a str> {
        let word = self.peek().strip_prefix('"')?.strip_suffix('"')?;
        self.next();
        Some(word)
    }

    fn term(&mut self) -> Check<Side<'a>> {
        if self.take("ctx") {
            self.require(".")?;
            let field = self.peek();
            if !self.sample.fields().contains_key(field) {
                return self.fail("is not a context field of this hook");
            }
            return Ok(Side::Field(self.next()));
        }
        let token = self.peek();
        let number = token.len() <= 3 && token.bytes().all(|c| c.is_ascii_digit());
        if token.is_empty() || !(number || self.locals.contains(&token)) {
            return self.fail("is not a number, a local or a context field");
        }
        self.next();
        Ok(Side::Other)
    }

    fn sum(&mut self) -> Check<Side<'a>> {
        let mut side = self.term()?;
        while matches!(self.peek(), "+" | "-" | "*" | "%") {
            self.next();
            self.term()?;
            side = Side::Other;
        }
        Ok(side)
    }

    fn side(&mut self) -> Check<Side<'a>> {
        match self.word() {
            Some(word) => Ok(Side::Word(word)),
            None => self.sum(),
        }
    }

    fn test(&mut self) -> Check {
        loop {
            let left = self.side()?;
            if matches!(self.peek(), "==" | "~=" | "<" | ">" | "<=" | ">=") {
                self.next();
                let at = self.tokens;
                let right = self.side()?;
                if let (Side::Field(field), Side::Word(word))
                | (Side::Word(word), Side::Field(field)) = (left, right)
                    && !self.sample.can_hold(field, word)
                {
                    self.tokens = at;
                    return self.fail(&format!("compares `{field}` with an unknown word"));
                }
            }
            if !self.take("and") && !self.take("or") {
                return Ok(());
            }
        }
    }

    fn value(&mut self, depth: u8) -> Check {
        if self.word().is_some() {
            return Ok(());
        }
        if !self.take("{") {
            self.take("-");
            return self.sum().map(drop);
        }
        if depth == MAX_TABLES {
            return self.fail("is nested too deeply");
        }
        let mut names = Vec::new();
        while !self.take("}") {
            // Luau keeps only the last of two equal keys. Refuse them here.
            if self.tokens.get(1).is_some_and(|t| t.1 == "=") {
                if names.contains(&self.peek()) {
                    return self.fail("is set twice");
                }
                names.push(self.name()?);
                self.next();
            }
            self.value(depth + 1)?;
            if !self.take(",") && self.peek() != "}" {
                return self.fail("found where `,` or `}` was expected");
            }
        }
        Ok(())
    }

    fn branch(&mut self) -> Check {
        self.test()?;
        self.require("then")?;
        self.block()
    }

    fn block(&mut self) -> Check {
        if self.blocks == MAX_BLOCKS {
            return self.fail("is nested too deeply");
        }
        self.blocks += 1;
        let scope = self.locals.len();
        loop {
            if self.take("local") {
                let name = self.name()?;
                self.require("=")?;
                self.test()?;
                self.locals.push(name);
            } else if self.take("if") {
                self.branch()?;
                while self.take("elseif") {
                    self.branch()?;
                }
                if self.take("else") {
                    self.block()?;
                }
                self.require("end")?;
            } else {
                break;
            }
        }
        if self.take("return") {
            self.value(0)?;
        }
        self.locals.truncate(scope);
        self.blocks -= 1;
        Ok(())
    }

    fn hook(&mut self) -> Check {
        for word in ["function", "(", "ctx", ")"] {
            self.require(word)?;
        }
        self.block()?;
        self.require("end")
    }
}

/// `contexts` is the module's complete input domain, one or more per hook.
pub(in crate::luau_host) fn check(source: &str, script: Script, contexts: &[Input]) -> Check {
    let tokens = lex(source)?;
    let sample = |hook: &str| contexts.iter().copied().find(|c| c.hook().1 == hook);
    let hooks = script.hooks();
    let mut parser = Parser {
        tokens: &tokens,
        sample: sample(hooks[0]).ok_or("module has no hooks")?,
        locals: Vec::new(),
        blocks: 0,
    };
    parser.require("return")?;
    if parser.take("{") {
        let mut seen = Vec::new();
        while !parser.take("}") {
            let hook = parser.peek();
            parser.sample = match sample(hook) {
                Some(input) if !seen.contains(&hook) => input,
                _ => return parser.fail(&format!("is not one new hook of {hooks:?}")),
            };
            seen.push(parser.next());
            parser.require("=")?;
            parser.hook()?;
            if !parser.take(",") && parser.peek() != "}" {
                return parser.fail("found where `,` or `}` was expected");
            }
        }
        if seen.is_empty() {
            return Err("module defines no hook".into());
        }
    } else {
        parser.hook()?;
    }
    if parser.tokens.is_empty() {
        Ok(())
    } else {
        parser.fail("follows the end of the module")
    }
}

/// Copy a returned value into plain data. Only bounded words, integers, records
/// and lists can leave the VM.
pub(super) fn plain(value: &mlua::Value, depth: u8) -> Check<Value> {
    match value {
        mlua::Value::Integer(n) => Ok(Value::from(*n)),
        mlua::Value::String(s) => match s.to_str() {
            Ok(text) if text.len() <= 48 => Ok(Value::from(&*text)),
            _ => Err("returned an invalid string".into()),
        },
        mlua::Value::Table(t) if depth < MAX_TABLES && t.metatable().is_none() => {
            let (mut record, mut list) = (serde_json::Map::new(), Vec::new());
            for pair in t.pairs::<mlua::Value, mlua::Value>().take(9) {
                let (key, item) = pair.map_err(|e| e.to_string())?;
                let item = plain(&item, depth + 1)?;
                match key {
                    mlua::Value::String(name) => {
                        record.insert(name.to_string_lossy(), item);
                    }
                    mlua::Value::Integer(i) if usize::try_from(i) == Ok(list.len() + 1) => {
                        list.push(item);
                    }
                    _ => return Err("returned a sparse or unnamed field".into()),
                }
            }
            match (record.len(), list.len()) {
                (0..=8, 0) => Ok(Value::Object(record)),
                (0, 1..=8) => Ok(Value::Array(list)),
                _ => Err("returned a mixed or oversized table".into()),
            }
        }
        other => Err(format!("returned an unsupported {}", other.type_name())),
    }
}
