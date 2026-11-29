use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
const BINARY_SNIFF_LEN: usize = 8 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineEnding {
    #[default]
    Lf,
    CrLf,
}

impl LineEnding {
    pub fn label(self) -> &'static str {
        match self {
            LineEnding::Lf => "LF",
            LineEnding::CrLf => "CRLF",
        }
    }

    fn detect(text: &str) -> Self {
        let crlf = text.matches("\r\n").count();
        let lf = text.matches('\n').count() - crlf;
        if crlf > lf {
            LineEnding::CrLf
        } else {
            LineEnding::Lf
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub path: Option<PathBuf>,
    pub line_ending: LineEnding,
    pub has_bom: bool,
    pub lossy: bool,
    pub name: Option<String>,
}

#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Binary,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "{e}"),
            LoadError::Binary => write!(f, "This looks like a binary file and cannot be edited."),
        }
    }
}

impl From<io::Error> for LoadError {
    fn from(e: io::Error) -> Self {
        LoadError::Io(e)
    }
}

impl Document {
    pub fn load(path: &Path) -> Result<(Self, String), LoadError> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let doc = Document { path: Some(path.to_path_buf()), ..Default::default() };
                return Ok((doc, String::new()));
            }
            Err(e) => return Err(e.into()),
        };

        let sniff = &bytes[..bytes.len().min(BINARY_SNIFF_LEN)];
        if sniff.contains(&0) {
            return Err(LoadError::Binary);
        }

        let has_bom = bytes.starts_with(UTF8_BOM);
        let body = if has_bom { &bytes[UTF8_BOM.len()..] } else { &bytes[..] };
        let (text, lossy) = match std::str::from_utf8(body) {
            Ok(s) => (s.to_owned(), false),
            Err(_) => (String::from_utf8_lossy(body).into_owned(), true),
        };

        let line_ending = LineEnding::detect(&text);
        let text = text.replace("\r\n", "\n");

        let doc = Document { path: Some(path.to_path_buf()), line_ending, has_bom, lossy, name: None };
        Ok((doc, text))
    }

    pub fn save(&self, text: &str) -> io::Result<()> {
        let path = self
            .path
            .as_deref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document has no path"))?;

        let mut out = Vec::with_capacity(text.len() + 16);
        if self.has_bom {
            out.extend_from_slice(UTF8_BOM);
        }
        match self.line_ending {
            LineEnding::Lf => out.extend_from_slice(text.as_bytes()),
            LineEnding::CrLf => out.extend_from_slice(text.replace('\n', "\r\n").as_bytes()),
        }

        let tmp = temp_path_for(path);
        let result = (|| {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&out)?;
            file.sync_all()?;
            if let Ok(meta) = fs::metadata(path) {
                fs::set_permissions(&tmp, meta.permissions())?;
            }
            fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }

    pub fn file_name(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .or_else(|| self.name.clone())
            .unwrap_or_else(|| "Untitled".to_owned())
    }

    pub fn rename(&mut self, new_name: &str) -> io::Result<()> {
        let new_name = new_name.trim();
        if new_name.is_empty()
            || new_name == "."
            || new_name == ".."
            || new_name.contains(['/', '\\'])
        {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "That is not a valid file name."));
        }

        let Some(old) = self.path.as_deref() else {
            self.name = Some(new_name.to_owned());
            return Ok(());
        };
        let target = old.with_file_name(new_name);
        if target == old {
            return Ok(());
        }

        if old.exists() {
            let same_file = match (fs::canonicalize(old), fs::canonicalize(&target)) {
                (Ok(a), Ok(b)) => a == b,
                _ => false,
            };
            if target.exists() && !same_file {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!("\"{new_name}\" already exists."),
                ));
            }
            fs::rename(old, &target)?;
        }
        self.path = Some(target);
        Ok(())
    }

    pub fn encoding_label(&self) -> &'static str {
        if self.has_bom { "UTF-8 BOM" } else { "UTF-8" }
    }
}

fn temp_path_for(path: &Path) -> PathBuf {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    path.with_file_name(format!(".{name}.ste-tmp"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ste-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn round_trips_crlf_and_bom() {
        let path = scratch("crlf.txt");
        fs::write(&path, b"\xEF\xBB\xBFa\r\nb\r\n").unwrap();
        let (doc, text) = Document::load(&path).unwrap();
        assert_eq!(text, "a\nb\n");
        assert_eq!(doc.line_ending, LineEnding::CrLf);
        assert!(doc.has_bom);
        doc.save(&text).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFa\r\nb\r\n");
    }

    #[test]
    fn missing_file_opens_empty() {
        let path = scratch("does-not-exist.yml");
        let (doc, text) = Document::load(&path).unwrap();
        assert!(text.is_empty());
        assert_eq!(doc.file_name(), "does-not-exist.yml");
    }

    #[test]
    fn renames_on_disk() {
        let path = scratch("before.txt");
        let _ = fs::remove_file(scratch("after.md"));
        fs::write(&path, b"x").unwrap();
        let (mut doc, _) = Document::load(&path).unwrap();
        doc.rename("after.md").unwrap();
        assert_eq!(doc.file_name(), "after.md");
        assert!(!path.exists());
        assert_eq!(fs::read(scratch("after.md")).unwrap(), b"x");
    }

    #[test]
    fn rename_refuses_existing_and_bad_names() {
        let a = scratch("keep-a.txt");
        let b = scratch("keep-b.txt");
        fs::write(&a, b"a").unwrap();
        fs::write(&b, b"b").unwrap();
        let (mut doc, _) = Document::load(&a).unwrap();
        assert!(doc.rename("keep-b.txt").is_err());
        assert!(doc.rename("x/y").is_err());
        assert!(doc.rename("  ").is_err());
        assert_eq!(fs::read(&b).unwrap(), b"b");
    }

    #[test]
    fn untitled_rename_only_sets_name() {
        let mut doc = Document::default();
        doc.rename("draft.md").unwrap();
        assert_eq!(doc.file_name(), "draft.md");
        assert!(doc.path.is_none());
    }

    #[test]
    fn rejects_binary() {
        let path = scratch("bin.dat");
        fs::write(&path, [0u8, 1, 2, 3]).unwrap();
        assert!(matches!(Document::load(&path), Err(LoadError::Binary)));
    }
}
