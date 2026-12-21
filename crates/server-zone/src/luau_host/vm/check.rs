//! An allowlist of complete typed productions, including unreachable branches.
//! Only straight-line integer expressions and returning branches are accepted.
//! No call sites, looping constructs, external names or dynamic field reads.
use super::Input;

fn lex(source: &str) -> Option<Vec<&str>> {
    if source.len() > 65_536 || source.contains(['\0', '\r']) {
        return None;
    }
    let body = source.strip_prefix("--!strict\n")?;
    let mut tokens = Vec::new();
    for line in body.lines() {
        let mut rest = line.trim_start();
        if rest.starts_with("--") && !rest.starts_with("--[") && !rest.starts_with("--!") {
            continue;
        }
        while !rest.is_empty() {
            if tokens.len() >= 256 {
                return None;
            }
            let n = rest
                .as_bytes()
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
                .count();
            let len = if n > 0 {
                n
            } else if let Some(quoted) = rest.strip_prefix('"') {
                let i = quoted.find('"')?;
                i + 2
            } else if ["==", ">=", "<="].iter().any(|t| rest.starts_with(t)) {
                2
            } else if rest.as_bytes()[0].is_ascii_punctuation() {
                1
            } else {
                return None;
            };
            let (token, next) = rest.split_at_checked(len)?;
            tokens.push(token);
            rest = next.trim_start();
        }
    }
    Some(tokens)
}

struct Parser<'a> {
    tokens: &'a [&'a str],
    ambient: bool,
}

impl Parser<'_> {
    fn take(&mut self, word: &str) -> bool {
        if self.tokens.first() != Some(&word) {
            return false;
        }
        self.tokens = &self.tokens[1..];
        true
    }

    fn number(&mut self) -> bool {
        if self.take("ctx") {
            return self.take(".")
                && if self.ambient {
                    self.take("crowd") || self.take("cycle")
                } else {
                    self.take("from") || self.take("to")
                };
        }
        let Some(&v) = self.tokens.first() else {
            return false;
        };
        v.len() <= 3 && v.bytes().all(|c| c.is_ascii_digit()) && self.take(v)
    }

    fn expression(&mut self) -> bool {
        if !self.number() {
            return false;
        }
        while self.take("+") || self.take("%") {
            if !self.number() {
                return false;
            }
        }
        true
    }

    fn condition(&mut self) -> bool {
        self.expression()
            && ["==", ">=", "<=", "<", ">"]
                .into_iter()
                .any(|op| self.take(op))
            && self.expression()
            && self.take("then")
    }

    fn proposal(&mut self) -> bool {
        if !self.take("return") || !self.take("{") {
            return false;
        }
        let typed = if self.ambient {
            self.take("bark") && self.take("=") && self.expression()
        } else {
            self.take("taunt")
                && self.take("=")
                && (self.take(r#""mob_bell_archon""#) || self.take(r#""npc_ambient_bellkeeper""#))
        };
        typed && self.take("}")
    }

    fn body(&mut self) -> bool {
        while self.take("if") {
            if !self.condition() || !self.proposal() {
                return false;
            }
            while self.take("elseif") {
                if !self.condition() || !self.proposal() {
                    return false;
                }
            }
            if self.take("else") {
                return self.proposal() && self.take("end");
            }
            if !self.take("end") {
                return false;
            }
        }
        self.proposal()
    }
}

pub(in crate::luau_host) fn permitted(source: &str, input: Input) -> bool {
    let Some(tokens) = lex(source) else {
        return false;
    };
    let Some(tail) = tokens.strip_prefix(&["return", "function", "(", "ctx", ")"][..]) else {
        return false;
    };
    let mut parser = Parser {
        tokens: tail,
        ambient: matches!(input, Input::Ambient { .. }),
    };
    parser.body() && parser.tokens == ["end"]
}
