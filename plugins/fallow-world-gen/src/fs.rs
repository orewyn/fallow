//! The files of the extracted vanilla data. In a plugin they come from the host
//! (`host:vanilla-data/files`), and a path is relative to `data/vanilla/<version>`. Natively,
//! where the tests run, they are files on disk.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::borrow::Borrow;

/// A path of the data, with `/` between its names.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PathBuf(String);

/// The borrowed form is the same type: the data has few paths, and they are short.
pub type Path = PathBuf;

impl PathBuf {
    /// The path of this text.
    pub fn from(path: impl AsRef<str>) -> Self {
        Self(path.as_ref().to_string())
    }

    /// As [`Self::from`], under the name that `std` gives it.
    #[cfg(test)]
    pub(crate) fn new(path: impl AsRef<str>) -> Self {
        Self::from(path)
    }

    /// `name` under this path; the empty path is the data folder itself.
    #[must_use]
    pub fn join(&self, name: impl AsRef<str>) -> Self {
        let name = name.as_ref();
        if self.0.is_empty() {
            return Self::from(name);
        }
        Self(alloc::format!("{}/{name}", self.0))
    }

    /// The path with `name` in place of its last name.
    #[must_use]
    pub fn with_file_name(&self, name: &str) -> Self {
        let parent = self.0.rsplit_once('/').map_or("", |(parent, _)| parent);
        Self::from(parent).join(name)
    }

    /// The path as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The last name of the path.
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or_default()
    }

    /// A copy, as `std`'s borrowed path gives one.
    #[must_use]
    pub fn to_path_buf(&self) -> Self {
        self.clone()
    }

    /// The last name without what follows its last dot.
    #[must_use]
    pub fn file_stem(&self) -> &str {
        let name = self.name();
        name.rsplit_once('.').map_or(name, |(stem, _)| stem)
    }

    /// For messages.
    #[must_use]
    pub fn display(&self) -> &str {
        &self.0
    }

    /// Whether there is a file here.
    #[must_use]
    pub fn is_file(&self) -> bool {
        backend::size(&self.0).is_ok()
    }

    /// Whether there is a folder here.
    #[must_use]
    pub fn is_dir(&self) -> bool {
        backend::list(&self.0).is_ok()
    }

    /// Whether there is a file or a folder here.
    #[must_use]
    pub fn exists(&self) -> bool {
        self.is_file() || self.is_dir()
    }
}

impl core::fmt::Display for PathBuf {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The text of the file `path`.
///
/// # Errors
///
/// When there is no such file or it is not UTF-8.
pub fn read_to_string(path: impl Borrow<Path>) -> Result<String, String> {
    backend::read(&path.borrow().0)
}

/// What the folder `path` holds.
///
/// # Errors
///
/// When there is no such folder.
pub fn read_dir(path: impl Borrow<Path>) -> Result<Vec<PathBuf>, String> {
    let path = path.borrow();
    Ok(backend::list(&path.0)?
        .iter()
        .map(|name| path.join(name.trim_end_matches('/')))
        .collect())
}

#[cfg(target_arch = "wasm32")]
mod backend {
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    use orewyn::vanilla_data;

    pub(super) fn size(path: &str) -> Result<u64, String> {
        vanilla_data::size(path).map_err(|e| e.to_string())
    }

    pub(super) fn read(path: &str) -> Result<String, String> {
        let bytes = vanilla_data::read(path).map_err(|e| e.to_string())?;
        String::from_utf8(bytes).map_err(|e| e.to_string())
    }

    pub(super) fn list(path: &str) -> Result<Vec<String>, String> {
        vanilla_data::list(path).map_err(|e| e.to_string())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    extern crate std;

    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    pub(super) fn size(path: &str) -> Result<u64, String> {
        let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if meta.is_file() {
            return Ok(meta.len());
        }
        Err("not a file".to_string())
    }

    pub(super) fn read(path: &str) -> Result<String, String> {
        std::fs::read_to_string(path).map_err(|e| e.to_string())
    }

    pub(super) fn list(path: &str) -> Result<Vec<String>, String> {
        let entries = std::fs::read_dir(path).map_err(|e| e.to_string())?;
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .map(|e| {
                let slash = if e.path().is_dir() { "/" } else { "" };
                std::format!("{}{slash}", e.file_name().to_string_lossy())
            })
            .collect();
        names.sort();
        Ok(names)
    }
}
