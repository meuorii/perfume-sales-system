use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use zeroize::Zeroizing;

pub struct Files {
    pub backend: PathBuf,
    root: PathBuf,
}
pub struct Lock(PathBuf);
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
impl Files {
    pub fn new() -> Result<Self, &'static str> {
        let backend = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        if !backend.is_absolute() || !backend.is_dir() {
            return Err("Cannot locate backend");
        }
        let root = backend
            .parent()
            .ok_or("Cannot locate repository")?
            .to_owned();
        let git_root = Command::new("git")
            .current_dir(&root)
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .map_err(|_| "Git is required")?;
        let git_root = String::from_utf8(git_root.stdout).map_err(|_| "Cannot locate Git root")?;
        if !git_root.trim().is_empty() {
            let actual = Path::new(git_root.trim())
                .canonicalize()
                .map_err(|_| "Cannot locate Git root")?;
            if actual
                != root
                    .canonicalize()
                    .map_err(|_| "Cannot locate repository")?
            {
                return Err("Backend must be inside the HSI repository root");
            }
        } else {
            return Err("Backend must be inside a Git repository");
        }
        let files = Self { backend, root };
        for name in [
            ".env",
            ".env.migration",
            ".env.setup-pending",
            ".env.setup-lock",
        ] {
            files.check_private(&files.backend.join(name))?;
        }
        Ok(files)
    }
    fn check_private(&self, path: &Path) -> Result<(), &'static str> {
        let relative = path
            .strip_prefix(&self.root)
            .map_err(|_| "Invalid private file location")?;
        let ignored = Command::new("git")
            .current_dir(&self.root)
            .args(["check-ignore", "-q", "--no-index", "--"])
            .arg(relative)
            .status()
            .map_err(|_| "Git is required to verify private files")?;
        let tracked = Command::new("git")
            .current_dir(&self.root)
            .args(["ls-files", "--"])
            .arg(relative)
            .output()
            .map_err(|_| "Cannot inspect Git tracking")?;
        if !ignored.success() || !tracked.status.success() || !tracked.stdout.is_empty() {
            return Err("Private backend files must be ignored and untracked by Git");
        }
        if let Ok(meta) = fs::symlink_metadata(path)
            && (!meta.is_file() || meta.file_type().is_symlink())
        {
            return Err("Private configuration must be a regular file");
        }
        Ok(())
    }
    pub fn lock(&self) -> Result<Lock, &'static str> {
        let path = self.backend.join(".env.setup-lock");
        self.check_private(&path)?;
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(
                |_| "Setup lock exists or cannot be created; check for another setup process",
            )?;
        Ok(Lock(path))
    }
    pub fn read(&self, name: &str) -> Result<BTreeMap<String, Zeroizing<String>>, &'static str> {
        let path = self.backend.join(name);
        self.check_private(&path)?;
        if !path.exists() {
            return Ok(BTreeMap::new());
        }
        let text = Zeroizing::new(
            fs::read_to_string(path).map_err(|_| "Cannot read private configuration")?,
        );
        let mut values = BTreeMap::new();
        for line in text.lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let mut entries = dotenvy::from_read_iter(line.as_bytes());
            let (key, value) = entries
                .next()
                .ok_or("Unsupported environment file format")?
                .map_err(|_| "Unsupported environment file format")?;
            if entries.next().is_some() || values.insert(key, Zeroizing::new(value)).is_some() {
                return Err("Duplicate or unsupported environment entries");
            }
        }
        Ok(values)
    }
    pub fn update(
        &self,
        name: &str,
        template: &str,
        updates: &[(&str, &str)],
    ) -> Result<(), &'static str> {
        let path = self.backend.join(name);
        self.check_private(&path)?;
        // Reject ambiguous files before replacing any content.
        let current = self.read(name)?;
        if path.exists()
            && updates
                .iter()
                .all(|(key, value)| current.get(*key).is_some_and(|v| v.as_str() == *value))
        {
            return Ok(());
        }
        let original = Zeroizing::new(if path.exists() {
            fs::read_to_string(&path).map_err(|_| "Cannot read private configuration")?
        } else {
            template.to_owned()
        });
        let newline = if original.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut output = Zeroizing::new(String::new());
        let mut seen = vec![false; updates.len()];
        for line in original.lines() {
            let key = line
                .trim_start()
                .strip_prefix("export ")
                .unwrap_or(line.trim_start())
                .split_once('=')
                .map(|(key, _)| key.trim());
            if let Some((index, (name, value))) = updates
                .iter()
                .enumerate()
                .find(|(_, (name, _))| Some(*name) == key)
            {
                append(&mut output, name, value, newline)?;
                seen[index] = true;
            } else {
                output.push_str(line);
                output.push_str(newline);
            }
        }
        for (index, (name, value)) in updates.iter().enumerate() {
            if !seen[index] {
                append(&mut output, name, value, newline)?;
            }
        }
        let mut temp = tempfile::Builder::new()
            .prefix(".env.setup-")
            .tempfile_in(&self.backend)
            .map_err(|_| "Cannot create a private temporary file")?;
        self.check_private(temp.path())?;
        temp.write_all(output.as_bytes())
            .and_then(|_| temp.as_file().sync_all())
            .map_err(|_| "Cannot write private configuration")?;
        temp.persist(path)
            .map_err(|_| "Cannot replace private configuration")?;
        Ok(())
    }
    pub fn remove_pending(&self) -> Result<(), &'static str> {
        let path = self.backend.join(".env.setup-pending");
        self.check_private(&path)?;
        if path.exists() {
            fs::remove_file(path).map_err(|_| "Cannot remove completed recovery file")?;
        }
        Ok(())
    }
}
fn append(out: &mut String, key: &str, value: &str, newline: &str) -> Result<(), &'static str> {
    if value.contains(['\'', '\r', '\n']) {
        return Err("A configuration value cannot be safely stored");
    }
    out.push_str(key);
    out.push_str("='");
    out.push_str(value);
    out.push('\'');
    out.push_str(newline);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_values_reject_line_injection() {
        let mut output = String::new();
        assert!(append(&mut output, "DATABASE_URL", "a\nb", "\n").is_err());
        assert!(append(&mut output, "DATABASE_URL", "a'b", "\n").is_err());
        assert!(output.is_empty());
    }
}
