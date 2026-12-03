#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FileContent {
    pub lang: LangTag,
    pub content: String,
}

impl FileContent {
    pub fn new(lang: LangTag, content: String) -> Self {
        Self { lang, content }
    }
}

use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct LangTag(String);

impl LangTag {
    pub fn new(s: String) -> Option<LangTag> {
        if s.is_empty() || s.chars().any(char::is_whitespace) {
            return None;
        }
        Some(Self(s))
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl Display for LangTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct PrintablePath(String);

impl PrintablePath {
    pub fn new(s: String) -> Option<PrintablePath> {
        if s.is_empty() || s.chars().any(|c| c == '\n') {
            return None;
        }
        Some(Self(s))
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for PrintablePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)?;
        Ok(())
    }
}
