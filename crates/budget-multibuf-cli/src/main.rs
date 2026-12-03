use std::fs::{self, read_to_string};

use anyhow::{Context, Result};
use argh::FromArgs;
use budget_multibuf_core::{FileContent, PrintablePath, IndexMap, LangTag, parse, write};

#[derive(FromArgs)]
#[argh(description = "Budget multibuffer.")]
struct Cli {
    #[argh(subcommand)]
    cmd: Cmd,
}

#[derive(FromArgs)]
#[argh(subcommand)]
enum Cmd {
    Create(Create),
    Apply(Apply),
}

/// Write multibuffer to stdout.
#[derive(FromArgs)]
#[argh(subcommand, name = "create")]
struct Create {
    /// files to include
    #[argh(positional)]
    file_paths: Vec<String>,

    /// files with overriden language, as PATH=LANG
    #[argh(option, short = 'l')]
    lang: Vec<LangOverride>,
}

struct LangOverride {
    path: String,
    lang: LangTag,
}

impl std::str::FromStr for LangOverride {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (path, lang) = s.rsplit_once('=').ok_or("expected PATH=LANG")?;
        let lang = LangTag::new(lang.to_owned()).ok_or_else(|| format!("invalid lang `{lang}`"))?;
        Ok(Self {
            path: path.to_owned(),
            lang,
        })
    }
}
/// Write a multibuffer (taken thru stdin) back to files.
#[derive(FromArgs)]
#[argh(subcommand, name = "apply")]
struct Apply {}

fn main() -> Result<()> {
    let cli: Cli = argh::from_env();
    match cli.cmd {
        Cmd::Create(c) => create(&c.file_paths, &c.lang),
        Cmd::Apply(_) => apply(&std::io::read_to_string(std::io::stdin())?),
    }
}

fn create(file_paths: &[String], lang_overrides: &[LangOverride]) -> Result<()> {
    let files: Result<IndexMap<PrintablePath, FileContent>> = file_paths
        .iter()
        .map(|path| {
            let content = read_to_string(path)?;
            Ok((
                path.to_owned(),
                LangTag::new(palate::detect(path, &content).to_string())
                    .expect("palate returned invalid lang"),
                content,
            ))
        })
        .chain(lang_overrides.iter().map(|lo| {
            Ok((
                lo.path.to_owned(),
                lo.lang.to_owned(),
                read_to_string(&lo.path)?,
            ))
        }))
        .map(|res| {
            res.and_then(|(path, lang, content)| {
                Ok((
                    PrintablePath::new(path).context("invalid path")?,
                    FileContent {
                        lang,
                        content: content,
                    },
                ))
            })
        })
        .collect();
    print!("{}", write(files?));
    Ok(())
}

fn apply(multibuffer: &str) -> Result<()> {
    let files = parse(multibuffer)?;
    for (path, FileContent { content, .. }) in files {
        fs::write(path.as_str(), content)?;
    }
    Ok(())
}
