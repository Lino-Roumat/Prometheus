//! Packs the skills in `skills` into one zip, which the program holds. See skills/README.md.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

/// What these have in common is there once.
const SHARED: [&str; 3] = ["docx", "xlsx", "pptx"];

fn files(folder: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut all: Vec<PathBuf> = fs::read_dir(folder)?.map(|e| e.map(|e| e.path())).collect::<io::Result<_>>()?;
    all.sort();
    for p in all {
        if p.is_dir() { files(&p, out)? } else { out.push(p) }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let from = Path::new("skills");
    println!("cargo:rerun-if-changed=skills");
    let to = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("skills.zip");
    let mut zip = zip::ZipWriter::new(File::create(to)?);
    let mut all = vec![];
    files(from, &mut all)?;
    for p in all {
        let name = p.strip_prefix(from).unwrap().to_string_lossy().replace('\\', "/");
        let names: Vec<String> = match name.strip_prefix("office/") {
            Some(rest) => SHARED.iter().map(|s| format!("{s}/scripts/office/{rest}")).collect(),
            None if name.contains('/') => vec![name],
            // the list and the notes about it
            None => continue,
        };
        let data = fs::read(&p)?;
        for name in names {
            zip.start_file(name, SimpleFileOptions::default())?;
            zip.write_all(&data)?;
        }
    }
    zip.finish()?;
    Ok(())
}
