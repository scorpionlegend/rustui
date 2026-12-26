//! Git services: repo browsing/file tree and authenticated cloning via libgit2.

use std::path::{Path, PathBuf};

use crate::ui::git_panel::FileTreeEntry;

/// Lists files/directories under `root` as a flat tree (depth-limited).
pub fn browse_repo(root: &Path, max_depth: usize, max_entries: usize) -> Result<Vec<FileTreeEntry>, String> {
    let mut out = Vec::new();
    walk(root, root, 0, max_depth, max_entries, &mut out)?;
    Ok(out)
}

fn walk(
    root: &Path,
    dir: &Path,
    depth: usize,
    max_depth: usize,
    max_entries: usize,
    out: &mut Vec<FileTreeEntry>,
) -> Result<(), String> {
    if out.len() >= max_entries || depth > max_depth {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("read dir {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        if out.len() >= max_entries {
            break;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" || name == "node_modules" {
            continue;
        }
        let is_dir = path.is_dir();
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        out.push(FileTreeEntry {
            name,
            path: rel,
            is_dir,
            depth,
        });
        if is_dir {
            walk(root, &path, depth + 1, max_depth, max_entries, out)?;
        }
    }
    Ok(())
}

/// Credentials for authenticated git cloning.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitAuth {
    pub username: Option<String>,
    pub password_or_token: Option<String>,
}

/// Clones a repository using libgit2 with optional HTTPS basic/token auth.
pub fn clone_repo(url: &str, dest: &Path, auth: &GitAuth) -> Result<PathBuf, String> {
    let mut callbacks = git2::RemoteCallbacks::new();
    let username = auth.username.clone();
    let token = auth.password_or_token.clone();
    callbacks.credentials(move |_url, username_from_url, allowed| {
        if allowed.contains(git2::CredentialType::USER_PASS_PLAINTEXT) {
            let user = username.clone().or_else(|| username_from_url.map(|s| s.to_string())).unwrap_or_else(|| "git".to_string());
            let pass = token.clone().unwrap_or_default();
            return git2::Cred::userpass_plaintext(&user, &pass);
        }
        if allowed.contains(git2::CredentialType::DEFAULT) {
            return git2::Cred::default();
        }
        Err(git2::Error::from_str("no supported git credentials"))
    });

    let mut fetch = git2::FetchOptions::new();
    fetch.remote_callbacks(callbacks);

    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(fetch);
    builder.clone(url, dest).map_err(|e| format!("git clone failed: {e}"))?;
    Ok(dest.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn browse_repo_lists_files() {
        let dir = std::env::temp_dir().join(format!("etui-git-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("README.md"), "hi").unwrap();
        fs::write(dir.join("src/main.rs"), "fn main(){}").unwrap();
        let entries = browse_repo(&dir, 4, 100).unwrap();
        assert!(entries.iter().any(|e| e.path == "README.md"));
        assert!(entries.iter().any(|e| e.path == "src/main.rs"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn clone_repo_local_smoke() {
        let base = std::env::temp_dir().join(format!("etui-git-clone-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dest = base.join("dest");
        fs::create_dir_all(&src).unwrap();
        let repo = git2::Repository::init(&src).unwrap();
        fs::write(src.join("README.md"), "hello").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(std::path::Path::new("README.md")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "init", &tree, &[]).unwrap();
        drop(tree);
        drop(repo);

        let cloned = clone_repo(src.to_string_lossy().as_ref(), &dest, &GitAuth::default()).unwrap();
        assert!(cloned.join("README.md").exists());
        let _ = fs::remove_dir_all(&base);
    }
}
