#![forbid(unsafe_code)]
//! SigmaOS-android-studio: Android Studio IDE model.
//!
//! Real implementation: projects, modules, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub sdk_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub id: String,
    pub project_id: String,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidStudioError {
    EmptyProjectName,
    DuplicateProject(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AndroidStudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyProjectName => write!(f, "project name must not be empty"),
            Self::DuplicateProject(id) => write!(f, "duplicate project {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AndroidStudioError {}

pub struct AndroidStudio {
    pub name: String,
    projects: BTreeMap<String, Project>,
    modules: BTreeMap<String, Module>,
}

impl AndroidStudio {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            projects: BTreeMap::new(),
            modules: BTreeMap::new(),
        }
    }

    pub fn add_project(&mut self, p: Project) -> Result<(), AndroidStudioError> {
        if p.name.trim().is_empty() {
            return Err(AndroidStudioError::EmptyProjectName);
        }
        let id = p.id.clone();
        if self.projects.contains_key(&id) {
            return Err(AndroidStudioError::DuplicateProject(id.clone()));
        }
        self.projects.insert(id, p);
        Ok(())
    }

    pub fn project_count(&self) -> usize {
        self.projects.len()
    }

    pub fn get_project(&self, id: &str) -> Option<&Project> {
        self.projects.get(id)
    }

    pub fn add_module(&mut self, m: Module) {
        self.modules.insert(m.id.clone(), m);
    }

    pub fn get_module(&self, id: &str) -> Option<&Module> {
        self.modules.get(id)
    }
    /// Iterate all project entries in id-sorted order.
    pub fn project_items(&self) -> impl Iterator<Item = &Project> {
        self.projects.values()
    }
    /// Iterate all module entries in id-sorted order.
    pub fn module_items(&self) -> impl Iterator<Item = &Module> {
        self.modules.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.projects.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.sdk_version)].join("\t")
            ));
        }
        for e in self.modules.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.project_id), flat(&e.language)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AndroidStudioError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AndroidStudioError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AndroidStudioError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_project(Project {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        sdk_version: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_module(Module {
                        id: v[0].to_string(),
                        project_id: v[1].to_string(),
                        language: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = AndroidStudio::new("AndroidStudio");
        assert_eq!(a.name, "AndroidStudio");
        assert_eq!(a.project_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = AndroidStudio::new("AndroidStudio");
        let project = Project {
            id: "p1".into(),
            name: "MyApp".into(),
            sdk_version: "34".into(),
        };
        a.add_project(project).unwrap();
        assert_eq!(a.project_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = AndroidStudio::new("AndroidStudio");
        let project = Project {
            id: "x".into(),
            name: "".into(),
            sdk_version: "x".into(),
        };
        assert!(a.add_project(project).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = AndroidStudio::new("AndroidStudio");
        let project = Project {
            id: "x".into(),
            name: "X".into(),
            sdk_version: "x".into(),
        };
        a.add_project(project).unwrap();
        let project2 = Project {
            id: "x".into(),
            name: "X".into(),
            sdk_version: "x".into(),
        };
        assert!(a.add_project(project2).is_err());
    }
}
