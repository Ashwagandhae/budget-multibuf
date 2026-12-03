use indexmap::IndexMap;

use thiserror::Error;

use crate::{
    file_content::{FileContent, PrintablePath, LangTag},
    header::{header_chk, trim_nonce},
};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("no first header")]
    MissingFirstHeader,

    #[error("line {line}: bad attribute `{text}`")]
    BadAttribute { line: usize, text: String },

    #[error("parse header error: {0}")]
    Header(ParseHeaderError),
}
pub fn parse(string: &str) -> Result<IndexMap<PrintablePath, FileContent>, ParseError> {
    let mut lines = string.split('\n');
    let first_line = lines.next().ok_or(ParseError::MissingFirstHeader)?;
    let (_, nonce) = first_line
        .rsplit_once(' ')
        .ok_or(ParseError::MissingFirstHeader)?;

    let (path, lang) = parse_multibuf_header(first_line, nonce).map_err(ParseError::Header)?;
    let mut res = IndexMap::new();
    let mut current_content: (_, _, Vec<String>) = (path, lang, Vec::new());
    for line in lines {
        let header = parse_multibuf_header(line, nonce);
        match header {
            Ok((path, lang)) => {
                res.insert(
                    current_content.0,
                    FileContent {
                        lang: current_content.1,
                        content: current_content.2.join("\n"),
                    },
                );
                current_content = (path, lang, Vec::new())
            }
            Err(ParseHeaderError::NonceMismatch) => {
                current_content.2.push(line.to_owned());
            }
            Err(e) => return Err(ParseError::Header(e)),
        }
    }
    res.insert(
        current_content.0,
        FileContent {
            lang: current_content.1,
            content: current_content.2.join("\n"),
        },
    );
    Ok(res)
}

#[derive(Debug, Error)]
pub enum ParseHeaderError {
    #[error("nonce not matching")]
    NonceMismatch,

    #[error("header missing parts, should have 4 space-seperated parts")]
    MissingParts,

    #[error("invalid lang")]
    InvalidLang { lang: String },

    #[error("invalid path")]
    InvalidPrintablePath { file_id: String },

    #[error("checksum mismatch")]
    ChecksumMismatch {
        chk: String,
        nonce: String,
        path: PrintablePath,
        lang: LangTag,
    },
}
pub fn parse_multibuf_header(
    line: &str,
    nonce: &str,
) -> Result<(PrintablePath, LangTag), ParseHeaderError> {
    let rest = trim_nonce(line, nonce)
        .ok_or(ParseHeaderError::NonceMismatch)?
        .trim_end();
    let (rest, chk) = rest
        .rsplit_once(' ')
        .ok_or(ParseHeaderError::MissingParts)?;
    let (path, lang) = rest
        .rsplit_once(' ')
        .ok_or(ParseHeaderError::MissingParts)?;
    let lang = LangTag::new(lang.to_owned()).ok_or_else(|| ParseHeaderError::InvalidLang {
        lang: lang.to_owned(),
    })?;
    let path = PrintablePath::new(path.to_owned()).ok_or_else(|| ParseHeaderError::InvalidPrintablePath {
        file_id: path.to_owned(),
    })?;

    let actual_chk = header_chk(nonce, &path, &lang);
    if actual_chk != chk {
        return Err(ParseHeaderError::ChecksumMismatch {
            chk: chk.to_owned(),
            nonce: nonce.to_owned(),
            path: path,
            lang,
        });
    }
    Ok((path, lang))
}
