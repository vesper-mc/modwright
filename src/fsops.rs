use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone)]
enum FsOp {
    CreateText { content: String, executable: bool },
    CreateBinary { bytes: Vec<u8>, executable: bool },
    UpdateText { content: String },
    DeleteFile,
    DeleteDir,
}

#[derive(Debug, Default, Clone)]
pub struct FsPlan {
    ops: BTreeMap<PathBuf, FsOp>,
}

impl FsPlan {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_text(
        &mut self,
        path: impl Into<PathBuf>,
        content: impl Into<String>,
        executable: bool,
    ) {
        let path = path.into();
        let content = normalize_line_endings(&path, &content.into());
        self.ops.insert(
            path,
            FsOp::CreateText {
                content,
                executable,
            },
        );
    }

    pub fn add_binary(
        &mut self,
        path: impl Into<PathBuf>,
        bytes: impl Into<Vec<u8>>,
        executable: bool,
    ) {
        let path = path.into();
        self.ops.insert(
            path,
            FsOp::CreateBinary {
                bytes: bytes.into(),
                executable,
            },
        );
    }

    /// Overwrites an existing text file verbatim without normalizing line endings.
    pub fn update_text(&mut self, path: impl Into<PathBuf>, content: impl Into<String>) {
        self.ops.insert(
            path.into(),
            FsOp::UpdateText {
                content: content.into(),
            },
        );
    }

    pub fn delete_file(&mut self, path: impl Into<PathBuf>) {
        self.ops.insert(path.into(), FsOp::DeleteFile);
    }

    pub fn delete_dir(&mut self, path: impl Into<PathBuf>) {
        self.ops.insert(path.into(), FsOp::DeleteDir);
    }

    pub fn paths(&self) -> Vec<String> {
        self.ops.keys().map(|path| display_rel_path(path)).collect()
    }

    pub fn text_content(&self, rel_path: &str) -> Option<&str> {
        let op = self.ops.get(Path::new(rel_path))?;
        match op {
            FsOp::CreateText { content, .. } | FsOp::UpdateText { content } => {
                Some(content.as_str())
            }
            FsOp::CreateBinary { .. } | FsOp::DeleteFile | FsOp::DeleteDir => None,
        }
    }

    pub fn describe(&self) -> Vec<String> {
        self.ops
            .iter()
            .map(|(path, op)| {
                let path = display_rel_path(path);
                match op {
                    FsOp::CreateText {
                        executable: true, ..
                    } => format!("create {path} (executable)"),
                    FsOp::CreateText {
                        executable: false, ..
                    } => format!("create {path}"),
                    FsOp::CreateBinary {
                        bytes,
                        executable: true,
                    } => format!("create {path} ({} bytes, executable)", bytes.len()),
                    FsOp::CreateBinary {
                        bytes,
                        executable: false,
                    } => format!("create {path} ({} bytes)", bytes.len()),
                    FsOp::UpdateText { .. } => format!("update {path}"),
                    FsOp::DeleteFile => format!("delete {path}"),
                    FsOp::DeleteDir => format!("delete {path}/"),
                }
            })
            .collect()
    }

    pub fn apply(&self, root: &Path) -> AppResult<()> {
        for (path, op) in &self.ops {
            let full_path = root.join(path);
            match op {
                FsOp::CreateText {
                    content,
                    executable,
                } => {
                    write_file(&full_path, content.as_bytes())?;
                    set_executable(&full_path, *executable)?;
                }
                FsOp::CreateBinary { bytes, executable } => {
                    write_file(&full_path, bytes)?;
                    set_executable(&full_path, *executable)?;
                }
                FsOp::UpdateText { content } => {
                    write_file(&full_path, content.as_bytes())?;
                }
                FsOp::DeleteFile => {
                    if full_path.exists() {
                        fs::remove_file(&full_path)
                            .map_err(|source| AppError::io(&full_path, source))?;
                    }
                }
                FsOp::DeleteDir => {
                    if full_path.exists() {
                        fs::remove_dir_all(&full_path)
                            .map_err(|source| AppError::io(&full_path, source))?;
                    }
                }
            }
        }

        Ok(())
    }
}

pub fn display_rel_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn write_file(path: &Path, bytes: &[u8]) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| AppError::io(parent, source))?;
    }

    fs::write(path, bytes).map_err(|source| AppError::io(path, source))
}

fn normalize_line_endings(path: &Path, text: &str) -> String {
    let is_bat = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("bat"));
    let lf = text.replace("\r\n", "\n");
    if is_bat { lf.replace('\n', "\r\n") } else { lf }
}

#[cfg(unix)]
fn set_executable(path: &Path, executable: bool) -> AppResult<()> {
    if !executable {
        return Ok(());
    }

    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)
        .map_err(|source| AppError::io(path, source))?
        .permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms).map_err(|source| AppError::io(path, source))
}

#[cfg(not(unix))]
fn set_executable(_path: &Path, _executable: bool) -> AppResult<()> {
    Ok(())
}
