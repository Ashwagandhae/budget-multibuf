mod file_content;
mod header;
mod parse;
mod write;

pub use crate::{
    file_content::{FileContent, PrintablePath, LangTag},
    parse::parse,
    write::write,
};
pub use indexmap::IndexMap;

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;

    use crate::{FileContent, PrintablePath, LangTag, parse, write};

    fn file_content(name: &str, tag: &str, content: &str) -> (PrintablePath, FileContent) {
        (
            PrintablePath::new(name.to_owned()).unwrap(),
            FileContent::new(LangTag::new(tag.to_owned()).unwrap(), content.to_owned()),
        )
    }

    #[test]
    fn test_write_parse() {
        let files: IndexMap<_, _> = [
            file_content("main1.rs", "rs", "six seven"),
            file_content("main2.rs", "rs", "\nsix seven"),
            file_content("main3.rs", "rs", "six seven\n"),
            file_content("main4.rs", "rs", "\nsix \n\nseven\n"),
            file_content("main5.py", "py", ""),
            file_content("main6.py", "py", "\n"),
            file_content("main7.py", "py", "\n\n"),
        ]
        .into();
        let s = write(files.clone());
        assert_eq!(files, parse(&s).unwrap());
    }
}
