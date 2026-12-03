use indexmap::IndexMap;
use itertools::Itertools;

use crate::{
    FileContent, PrintablePath,
    header::{file_header, trim_nonce},
};

/// `files` is an ordered map from some file identifier, e.g. path, to the FileContent.
pub fn write(files: IndexMap<PrintablePath, FileContent>) -> String {
    let nonce = generate_nonce(&files);
    files
        .iter()
        .map(|(path, file)| {
            format!(
                "{}\n{}",
                file_header(&nonce, &path, &file.lang),
                file.content
            )
        })
        .join("\n")
}

fn generate_nonce(files: &IndexMap<PrintablePath, FileContent>) -> String {
    loop {
        let nonce = format!("%{:08x}", rand::random::<u32>());
        let collides = files.iter().any(|(_, file)| {
            file.content
                .lines()
                .any(|line| trim_nonce(line, &nonce).is_some())
        });
        if collides {
            continue;
        }
        return nonce;
    }
}
