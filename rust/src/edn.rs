use std::fmt;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
pub enum Edn {
    Nil,
    Bool(bool),
    Int(i64),
    Str(String),
    Keyword(String),
    Symbol(String),
    Vector(Vec<Edn>),
    List(Vec<Edn>),
    Set(Vec<Edn>),
    Map(Vec<(Edn, Edn)>),
    Tagged(String, Box<Edn>),
}

pub fn keyword(name: &str) -> Edn {
    Edn::Keyword(name.to_string())
}

pub fn string(text: &str) -> Edn {
    Edn::Str(text.to_string())
}

pub fn parse(source: &str) -> Result<Edn, String> {
    let mut reader = Reader { chars: source.chars().peekable() };
    let value = reader.value()?;
    reader.skip_blank();
    match reader.chars.peek() {
        None => Ok(value),
        Some(c) => Err(format!("unexpected '{c}' after the top-level form")),
    }
}

struct Reader<'a> {
    chars: Peekable<Chars<'a>>,
}

fn is_delimiter(c: char) -> bool {
    c.is_whitespace() || ",()[]{}\";".contains(c)
}

impl Reader<'_> {
    fn skip_blank(&mut self) {
        while let Some(&c) = self.chars.peek() {
            if c == ';' {
                self.skip_line();
            } else if c.is_whitespace() || c == ',' {
                self.chars.next();
            } else {
                break;
            }
        }
    }

    fn skip_line(&mut self) {
        for c in self.chars.by_ref() {
            if c == '\n' {
                break;
            }
        }
    }

    fn value(&mut self) -> Result<Edn, String> {
        self.skip_blank();
        match self.chars.next() {
            None => Err("unexpected end of input".into()),
            Some('[') => self.sequence(']').map(Edn::Vector),
            Some('(') => self.sequence(')').map(Edn::List),
            Some('{') => self.sequence('}').and_then(pairs).map(Edn::Map),
            Some('"') => self.string().map(Edn::Str),
            Some(':') => Ok(Edn::Keyword(self.token(String::new()))),
            Some('#') => self.dispatch(),
            Some(c) if is_delimiter(c) => Err(format!("unexpected '{c}'")),
            Some(c) => Ok(atom(self.token(c.to_string()))),
        }
    }

    fn dispatch(&mut self) -> Result<Edn, String> {
        if self.chars.peek() == Some(&'{') {
            self.chars.next();
            return self.sequence('}').map(Edn::Set);
        }
        let tag = self.token(String::new());
        self.value().map(|value| Edn::Tagged(tag, Box::new(value)))
    }

    fn sequence(&mut self, close: char) -> Result<Vec<Edn>, String> {
        let mut values = Vec::new();
        loop {
            self.skip_blank();
            match self.chars.peek() {
                None => return Err(format!("missing '{close}'")),
                Some(&c) if c == close => {
                    self.chars.next();
                    return Ok(values);
                }
                Some(_) => values.push(self.value()?),
            }
        }
    }

    fn token(&mut self, mut text: String) -> String {
        while let Some(&c) = self.chars.peek() {
            if is_delimiter(c) {
                break;
            }
            text.push(c);
            self.chars.next();
        }
        text
    }

    fn string(&mut self) -> Result<String, String> {
        let mut text = String::new();
        loop {
            match self.chars.next() {
                None => return Err("unterminated string".into()),
                Some('"') => return Ok(text),
                Some('\\') => text.push(self.escape()?),
                Some(c) => text.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        match self.chars.next() {
            Some('n') => Ok('\n'),
            Some('t') => Ok('\t'),
            Some('r') => Ok('\r'),
            Some('u') => self.unicode(),
            Some(c) if c == '"' || c == '\\' => Ok(c),
            other => Err(format!("unknown string escape {other:?}")),
        }
    }

    fn unicode(&mut self) -> Result<char, String> {
        let digits: String = self.chars.by_ref().take(4).collect();
        u32::from_str_radix(&digits, 16)
            .ok()
            .and_then(char::from_u32)
            .ok_or_else(|| format!("bad unicode escape \\u{digits}"))
    }
}

fn pairs(values: Vec<Edn>) -> Result<Vec<(Edn, Edn)>, String> {
    if values.len() % 2 != 0 {
        return Err("map with an odd number of forms".into());
    }
    let mut iter = values.into_iter();
    let mut entries = Vec::new();
    while let (Some(key), Some(value)) = (iter.next(), iter.next()) {
        entries.push((key, value));
    }
    Ok(entries)
}

fn atom(token: String) -> Edn {
    match token.as_str() {
        "nil" => Edn::Nil,
        "true" => Edn::Bool(true),
        "false" => Edn::Bool(false),
        _ => token.parse().map(Edn::Int).unwrap_or(Edn::Symbol(token)),
    }
}

fn write_joined(f: &mut fmt::Formatter, open: &str, values: &[Edn], close: &str) -> fmt::Result {
    f.write_str(open)?;
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            f.write_str(" ")?;
        }
        write!(f, "{value}")?;
    }
    f.write_str(close)
}

fn write_string(f: &mut fmt::Formatter, text: &str) -> fmt::Result {
    f.write_str("\"")?;
    for c in text.chars() {
        match c {
            '"' => f.write_str("\\\"")?,
            '\\' => f.write_str("\\\\")?,
            '\n' => f.write_str("\\n")?,
            '\t' => f.write_str("\\t")?,
            '\r' => f.write_str("\\r")?,
            _ => write!(f, "{c}")?,
        }
    }
    f.write_str("\"")
}

fn write_map(f: &mut fmt::Formatter, entries: &[(Edn, Edn)]) -> fmt::Result {
    f.write_str("{")?;
    for (index, (key, value)) in entries.iter().enumerate() {
        if index > 0 {
            f.write_str(" ")?;
        }
        write!(f, "{key} {value}")?;
    }
    f.write_str("}")
}

impl fmt::Display for Edn {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Edn::Nil => f.write_str("nil"),
            Edn::Bool(value) => write!(f, "{value}"),
            Edn::Int(value) => write!(f, "{value}"),
            Edn::Str(text) => write_string(f, text),
            Edn::Keyword(name) => write!(f, ":{name}"),
            Edn::Symbol(name) => f.write_str(name),
            Edn::Vector(values) => write_joined(f, "[", values, "]"),
            Edn::List(values) => write_joined(f, "(", values, ")"),
            Edn::Set(values) => write_joined(f, "#{", values, "}"),
            Edn::Map(entries) => write_map(f, entries),
            Edn::Tagged(tag, value) => write!(f, "#{tag} {value}"),
        }
    }
}

pub fn write_lines(forms: &[Edn]) -> String {
    let lines: Vec<String> = forms.iter().map(Edn::to_string).collect();
    format!("[{}]\n", lines.join("\n "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(source: &str) -> String {
        parse(source).unwrap().to_string()
    }

    #[test]
    fn parses_item_map() {
        let parsed = parse(r#"{:id "a1" :areas #{:home :work} :n 3 :ok true :gone nil}"#).unwrap();
        let expected = Edn::Map(vec![
            (keyword("id"), string("a1")),
            (keyword("areas"), Edn::Set(vec![keyword("home"), keyword("work")])),
            (keyword("n"), Edn::Int(3)),
            (keyword("ok"), Edn::Bool(true)),
            (keyword("gone"), Edn::Nil),
        ]);
        assert_eq!(parsed, expected, "parse should read keywords, sets, ints, bools and nil");
    }

    #[test]
    fn round_trips_forms_it_does_not_model() {
        for source in [
            r#"#inst "2026-11-29T10:00:00Z""#,
            "(quote x/y 1.5 \\a)",
            r#"{:note "line\nbreak \"quoted\" back\\slash"}"#,
            "[:a/b -7 #{}]",
        ] {
            assert_eq!(round_trip(source), source, "write should reproduce {source}");
        }
    }

    #[test]
    fn treats_commas_and_comments_as_blank() {
        let parsed = parse("; header\n[1, 2 ; trailing\n 3]").unwrap();
        let expected = Edn::Vector(vec![Edn::Int(1), Edn::Int(2), Edn::Int(3)]);
        assert_eq!(parsed, expected, "parse should skip commas and ; comments");
    }

    #[test]
    fn rejects_malformed_input() {
        for source in ["[1 2", "{:a}", "\"open", "[1] 2", ""] {
            assert!(parse(source).is_err(), "parse should reject {source:?}");
        }
    }

    #[test]
    fn writes_one_form_per_line() {
        let text = write_lines(&[Edn::Int(1), Edn::Int(2)]);
        assert_eq!(text, "[1\n 2]\n", "write_lines should put each form on its own line");
    }
}
