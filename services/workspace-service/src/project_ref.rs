//! [`ProjectRef`]: how a Workspace points at a Project Bundle.
//!
//! `docs/02_ARCHITECTURE.md` §20: a Workspace "stores paths" to 0..N Project
//! directories, which need not be nested inside it. `docs/12_PROJECT_SYSTEM.md`
//! §4.4 says those paths are relative to the Workspace root, and PRJ-LAW-011 /
//! PRJ-LAW-026 forbid absolute or OS-specific paths in persisted state, so a
//! Workspace folder can be moved or synced between machines.
//!
//! A `ProjectRef` is therefore a *validated, normalized, `/`-separated
//! relative path*. The stored form is the same on every OS; conversion to a
//! native [`PathBuf`] happens only at the point of use ([`ProjectRef::resolve`]).

use std::fmt;
use std::path::{Component, Path, PathBuf};

use dataforge_data_model::error::ValidationError;
use dataforge_data_model::CoreError;
use serde::{Deserialize, Serialize};

/// Longest accepted reference, in bytes.
pub const MAX_PROJECT_REF_LEN: usize = 1024;

/// Characters that are control characters or invalid in a file name on at
/// least one supported OS. Rejecting them keeps every stored reference valid
/// everywhere (`\` in particular would be a separator on Windows).
const NON_PORTABLE: [char; 8] = ['\\', ':', '*', '?', '"', '<', '>', '|'];

/// A Project Bundle's location relative to the Workspace root.
///
/// Deserialization validates, so a `ProjectRef` read from disk is as
/// trustworthy as one built with [`ProjectRef::new`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ProjectRef(String);

impl ProjectRef {
    /// Validates `value` as a canonical reference.
    ///
    /// Canonical means: non-empty, at most [`MAX_PROJECT_REF_LEN`] bytes,
    /// components separated by single `/`, no leading or trailing `/`, no `.`
    /// components, no portability-hostile characters, and `..` allowed **only
    /// as a leading run** (`../shared/p.dfproject`) followed by at least one
    /// real name. Insisting on one canonical spelling means equal locations
    /// compare equal, so the project list can't hold the same Bundle twice
    /// under different spellings.
    ///
    /// # Errors
    /// [`CoreError::Validation`] naming the rule that failed.
    pub fn new(value: impl Into<String>) -> Result<Self, CoreError> {
        Self::try_from(value.into()).map_err(CoreError::from)
    }

    /// Builds a reference from a native path.
    ///
    /// `path` may be relative to the root, or absolute **and inside** `root`
    /// (what a file dialog hands back). `.` components are dropped; a path
    /// outside the root must be given relative, with explicit `..`, so that
    /// leaving the root is always a visible choice.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if the path is absolute but outside `root`,
    /// is not valid UTF-8, or does not form a canonical reference.
    pub fn from_path(path: &Path, root: &Path) -> Result<Self, CoreError> {
        let relative = if path.is_absolute() {
            path.strip_prefix(root).map_err(|_| {
                ValidationError::new(
                    "project path is outside the workspace root; give it relative to the root",
                )
            })?
        } else {
            path
        };
        let mut parts: Vec<&str> = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(name) => parts.push(
                    name.to_str()
                        .ok_or_else(|| ValidationError::new("project path is not valid UTF-8"))?,
                ),
                Component::ParentDir => parts.push(".."),
                Component::CurDir => {}
                Component::RootDir | Component::Prefix(_) => {
                    return Err(ValidationError::new(
                        "project path must be relative to the workspace root",
                    )
                    .into());
                }
            }
        }
        Self::new(parts.join("/"))
    }

    /// The canonical `/`-separated form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The native path of the referenced Bundle under `root`.
    #[must_use]
    pub fn resolve(&self, root: &Path) -> PathBuf {
        let mut path = root.to_path_buf();
        for component in self.0.split('/') {
            path.push(component);
        }
        path
    }
}

impl fmt::Display for ProjectRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<ProjectRef> for String {
    fn from(value: ProjectRef) -> Self {
        value.0
    }
}

impl TryFrom<String> for ProjectRef {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        validate(&value)?;
        Ok(Self(value))
    }
}

fn validate(value: &str) -> Result<(), ValidationError> {
    let err = |msg: &str| Err(ValidationError::new(format!("project reference {msg}")));
    if value.is_empty() {
        return err("must not be empty");
    }
    if value.len() > MAX_PROJECT_REF_LEN {
        return err("is too long");
    }
    if value.starts_with('/') {
        return err("must be relative to the workspace root");
    }
    if value
        .chars()
        .any(|c| c.is_control() || NON_PORTABLE.contains(&c))
    {
        return err("contains a character that is not portable across operating systems");
    }
    let mut seen_name = false;
    for component in value.split('/') {
        match component {
            "" => return err("has an empty component (doubled or trailing '/')"),
            "." => return err("must not contain '.' components; references are stored normalized"),
            ".." if seen_name => return err("may only use '..' at the start"),
            ".." => {}
            _ => seen_name = true,
        }
    }
    if !seen_name {
        return err("must name a directory below its leading '..' components");
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn canonical_references_are_accepted() {
        for ok in [
            "p.dfproject",
            "projects/a/p.dfproject",
            "../shared/p.dfproject",
            "../../x",
            "name with spaces/p",
            "ünïcode/проект",
            "a.b.c",
            "...",
        ] {
            assert_eq!(ProjectRef::new(ok).unwrap().as_str(), ok, "{ok:?}");
        }
    }

    #[test]
    fn non_canonical_or_unsafe_references_are_rejected() {
        let too_long = "a".repeat(MAX_PROJECT_REF_LEN + 1);
        for bad in [
            "",
            "/abs/path",
            "a//b",
            "a/b/",
            "./a",
            "a/./b",
            "a/../b",
            "..",
            "../..",
            "../",
            "a\\b",
            "C:/x",
            "a:b",
            "x*y",
            "nul\0byte",
            "tab\there",
            too_long.as_str(),
        ] {
            assert!(
                matches!(ProjectRef::new(bad), Err(CoreError::Validation(_))),
                "{bad:?} was accepted"
            );
        }
    }

    #[test]
    fn resolve_joins_under_the_root_one_component_at_a_time() {
        let root = Path::new("/ws");
        let r = ProjectRef::new("../shared/p.dfproject").unwrap();
        let expected: PathBuf = ["/ws", "..", "shared", "p.dfproject"].iter().collect();
        assert_eq!(r.resolve(root), expected);
    }

    #[test]
    fn from_path_normalizes_relative_paths() {
        let root = Path::new("/ws");
        let r = ProjectRef::from_path(Path::new("./a/./b/p"), root).unwrap();
        assert_eq!(r.as_str(), "a/b/p");
        let up = ProjectRef::from_path(Path::new("../other/p"), root).unwrap();
        assert_eq!(up.as_str(), "../other/p");
    }

    #[cfg(unix)]
    #[test]
    fn from_path_accepts_absolute_paths_inside_the_root_only() {
        let root = Path::new("/ws");
        let inside = ProjectRef::from_path(Path::new("/ws/team/p"), root).unwrap();
        assert_eq!(inside.as_str(), "team/p");

        for outside in ["/elsewhere/p", "/wsx/p", "/ws"] {
            assert!(
                matches!(
                    ProjectRef::from_path(Path::new(outside), root),
                    Err(CoreError::Validation(_))
                ),
                "{outside} accepted"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn from_path_rejects_non_utf8_components() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let bad = Path::new(OsStr::from_bytes(b"caf\xe9/p"));
        assert!(matches!(
            ProjectRef::from_path(bad, Path::new("/ws")),
            Err(CoreError::Validation(_))
        ));
    }

    #[test]
    fn serialization_is_a_plain_string_and_deserialization_validates() {
        let r = ProjectRef::new("a/p").unwrap();
        assert_eq!(serde_json::to_string(&r).unwrap(), "\"a/p\"");
        let back: ProjectRef = serde_json::from_str("\"a/p\"").unwrap();
        assert_eq!(back, r);
        for hostile in ["\"/etc/passwd\"", "\"a/../b\"", "\"\"", "\"..\""] {
            assert!(
                serde_json::from_str::<ProjectRef>(hostile).is_err(),
                "{hostile} deserialized"
            );
        }
    }
}
