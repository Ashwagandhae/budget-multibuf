use sha2::{Digest, Sha256};

use crate::{LangTag, file_content::PrintablePath};

pub fn header_chk(nonce: &str, path: &PrintablePath, lang: &LangTag) -> String {
    let mut h = Sha256::new();
    h.update(nonce.as_bytes());
    h.update(path.as_bytes());
    h.update(lang.as_bytes());
    let digest = h.finalize();
    digest[..3].iter().map(|b| format!("{b:02x}")).collect()
}

pub fn file_header(nonce: &str, path: &PrintablePath, lang: &LangTag) -> String {
    let chk = header_chk(nonce, path, lang);
    format!("{path} {lang} {chk} {nonce}")
}
pub fn trim_nonce<'a>(line: &'a str, nonce: &str) -> Option<&'a str> {
    line.strip_suffix('\r').unwrap_or(line).strip_suffix(nonce)
}
