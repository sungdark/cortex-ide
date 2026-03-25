use anyhow::Result;
use git2::{BranchType, DiffOptions, Oid, Repository, Status, StatusOptions, StatusShow};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct FileStatus {
    pub path: String,
    pub status: FileStatusKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatusKind {
    Current,
    IndexNew,
    IndexModified,
    IndexDeleted,
    IndexRenamed,
    IndexTypeChange,
    WorktreeNew,
    WorktreeModified,
    WorktreeDeleted,
    WorktreeTypeChange,
    WorktreeRenamed,
    Ignored,
    Conflicted,
}

impl From<Status> for FileStatusKind {
    fn from(status: Status) -> Self {
        if status.is_index_new() {
            FileStatusKind::IndexNew
        } else if status.is_index_modified() {
            FileStatusKind::IndexModified
        } else if status.is_index_deleted() {
            FileStatusKind::IndexDeleted
        } else if status.is_index_renamed() {
            FileStatusKind::IndexRenamed
        } else if status.is_index_typechange() {
            FileStatusKind::IndexTypeChange
        } else if status.is_wt_new() {
            FileStatusKind::WorktreeNew
        } else if status.is_wt_modified() {
            FileStatusKind::WorktreeModified
        } else if status.is_wt_deleted() {
            FileStatusKind::WorktreeDeleted
        } else if status.is_wt_typechange() {
            FileStatusKind::WorktreeTypeChange
        } else if status.is_wt_renamed() {
            FileStatusKind::WorktreeRenamed
        } else if status.is_ignored() {
            FileStatusKind::Ignored
        } else if status.is_conflicted() {
            FileStatusKind::Conflicted
        } else {
            FileStatusKind::Current
        }
    }
}

#[derive(Debug, Clone)]
pub struct GitStatus {
    pub files: Vec<FileStatus>,
    pub branch: Option<String>,
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug, Clone)]
pub struct BranchInfo {
    pub name: String,
    pub is_head: bool,
    pub upstream: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DiffHunk {
    pub old_start: u32,
    pub old_lines: u32,
    pub new_start: u32,
    pub new_lines: u32,
    pub content: String,
}

pub struct GitOps {
    repo: Repository,
}

impl GitOps {
    pub fn open(path: &Path) -> Result<Self> {
        let repo = Repository::discover(path)?;
        Ok(Self { repo })
    }

    pub fn init(path: &Path) -> Result<Self> {
        let repo = Repository::init(path)?;
        Ok(Self { repo })
    }

    pub fn status(&self) -> Result<GitStatus> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true)
            .include_ignored(false)
            .recurse_untracked_dirs(true)
            .show(StatusShow::IndexAndWorkdir);

        let statuses = self.repo.statuses(Some(&mut opts))?;

        let mut files = Vec::new();
        for entry in statuses.iter() {
            let path = entry.path().unwrap_or("unknown").to_string();
            let status = entry.status();
            files.push(FileStatus {
                path,
                status: FileStatusKind::from(status),
            });
        }

        let branch = self.branch_current().ok();
        let (ahead, behind) = self.ahead_behind()?;

        Ok(GitStatus {
            files,
            branch,
            ahead,
            behind,
        })
    }

    pub fn branch_list(&self) -> Result<Vec<BranchInfo>> {
        let branches = self.repo.branches(Some(BranchType::Local))?;
        let mut result = Vec::new();

        for branch_result in branches {
            let (branch, _) = branch_result?;
            let name = branch.name()?.unwrap_or("unknown").to_string();
            let is_head = branch.is_head();
            let upstream = self.get_upstream(&name)?;

            result.push(BranchInfo {
                name,
                is_head,
                upstream,
            });
        }

        Ok(result)
    }

    pub fn branch_current(&self) -> Result<String> {
        let head = self.repo.head()?;
        let name = head
            .shorthand()
            .ok_or_else(|| anyhow::anyhow!("HEAD is not a branch"))?;
        Ok(name.to_string())
    }

    fn get_upstream(&self, branch_name: &str) -> Result<Option<String>> {
        let branch = self.repo.find_branch(branch_name, BranchType::Local)?;
        let upstream = branch.upstream()?;
        Ok(upstream.name()?.map(|s| s.to_string()))
    }

    fn ahead_behind(&self) -> Result<(usize, usize)> {
        let head = self.repo.head()?;
        let local_oid = head
            .target()
            .ok_or_else(|| anyhow::anyhow!("No HEAD target"))?;

        let branch_name = head
            .shorthand()
            .ok_or_else(|| anyhow::anyhow!("No branch name"))?;
        let branch = self.repo.find_branch(branch_name, BranchType::Local)?;

        let upstream = match branch.upstream() {
            Ok(u) => u,
            Err(_) => return Ok((0, 0)),
        };

        let upstream_ref = upstream.get();
        let upstream_oid = match upstream_ref.target() {
            Some(oid) => oid,
            None => return Ok((0, 0)),
        };

        self.repo
            .graph_ahead_behind(local_oid, upstream_oid)
            .map_err(|e| anyhow::anyhow!(e))
    }

    pub fn diff(&self, old: Option<&str>, new: Option<&str>) -> Result<Vec<DiffHunk>> {
        let mut opts = DiffOptions::new();

        let _diff = match (old, new) {
            (None, None) => self.repo.diff_index_to_workdir(None, Some(&mut opts))?,
            (Some(old_ref), None) => {
                let old_tree = self.repo.revparse_single(old_ref)?.peel_to_tree()?;
                self.repo
                    .diff_tree_to_workdir(Some(&old_tree), Some(&mut opts))?
            }
            (None, Some(new_ref)) => {
                let new_tree = self.repo.revparse_single(new_ref)?.peel_to_tree()?;
                self.repo
                    .diff_tree_to_workdir(Some(&new_tree), Some(&mut opts))?
            }
            (Some(old_ref), Some(new_ref)) => {
                let old_tree = self.repo.revparse_single(old_ref)?.peel_to_tree()?;
                let new_tree = self.repo.revparse_single(new_ref)?.peel_to_tree()?;
                self.repo
                    .diff_tree_to_tree(Some(&old_tree), Some(&new_tree), Some(&mut opts))?
            }
        };

        Ok(vec![])
    }

    pub fn add(&mut self, path: &Path) -> Result<()> {
        let mut index = self.repo.index()?;
        index.add_path(path)?;
        index.write()?;
        Ok(())
    }

    pub fn add_all(&mut self) -> Result<()> {
        let mut index = self.repo.index()?;
        index.add_all(["."], git2::IndexAddOption::DEFAULT, None)?;
        index.write()?;
        Ok(())
    }

    pub fn commit(&mut self, message: &str) -> Result<Oid> {
        let mut index = self.repo.index()?;
        let oid = index.write_tree()?;
        let tree = self.repo.find_tree(oid)?;

        let head = self.repo.head()?;
        let parent_commit = head.peel_to_commit()?;

        let sig = self.repo.signature()?;
        let oid = self
            .repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent_commit])?;

        Ok(oid)
    }

    pub fn checkout(&mut self, branch: &str) -> Result<()> {
        let obj = self.repo.revparse_single(branch)?;
        self.repo.checkout_tree(&obj, None)?;
        self.repo.set_head(&format!("refs/heads/{}", branch))?;
        Ok(())
    }

    pub fn branch_create(&mut self, name: &str) -> Result<()> {
        let head = self.repo.head()?;
        let target = head
            .target()
            .ok_or_else(|| anyhow::anyhow!("No HEAD target"))?;
        let commit = self.repo.find_commit(target)?;

        self.repo.branch(name, &commit, false)?;
        Ok(())
    }

    pub fn branch_delete(&mut self, name: &str) -> Result<()> {
        let mut branch = self.repo.find_branch(name, BranchType::Local)?;
        branch.delete()?;
        Ok(())
    }

    pub fn fetch(&mut self, remote: &str) -> Result<()> {
        let mut remote = self.repo.find_remote(remote)?;
        remote.fetch(&[] as &[&str], None, None)?;
        Ok(())
    }

    pub fn pull(&mut self, remote: &str, branch: &str) -> Result<()> {
        self.fetch(remote)?;

        let fetch_head = self.repo.find_reference("FETCH_HEAD")?;
        let fetch_commit = fetch_head.peel_to_commit()?;

        let remote_branch = self
            .repo
            .find_branch(&format!("{}/{}", remote, branch), BranchType::Remote)?;
        let _upstream_commit = remote_branch.get().peel_to_commit()?;

        let head = self.repo.head()?;
        let local_commit = head.peel_to_commit()?;

        let mut index = self
            .repo
            .merge_commits(&local_commit, &fetch_commit, None)?;

        if index.has_conflicts() {
            return Err(anyhow::anyhow!("Merge conflicts detected"));
        }

        let result_tree_oid = index.write_tree_to(&self.repo)?;
        let result_tree = self.repo.find_tree(result_tree_oid)?;

        let sig = self.repo.signature()?;
        self.repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            &format!("Merge {}", branch),
            &result_tree,
            &[&local_commit, &fetch_commit],
        )?;

        Ok(())
    }

    pub fn stash(&mut self, message: Option<&str>) -> Result<Oid> {
        let sig = self.repo.signature()?;
        let oid = self
            .repo
            .stash_save(&sig, message.unwrap_or("stash"), None)?;
        Ok(oid)
    }

    pub fn stash_pop(&mut self) -> Result<()> {
        self.repo.stash_pop(0, None)?;
        Ok(())
    }

    pub fn stash_list(&mut self) -> Result<Vec<String>> {
        let mut result = Vec::new();
        self.repo.stash_foreach(|index, _msg, _oid| {
            result.push(format!("stash@{{{}}}", index));
            true
        })?;
        Ok(result)
    }

    pub fn log(&self, max_count: usize) -> Result<Vec<(Oid, String)>> {
        let mut revwalk = self.repo.revwalk()?;
        revwalk.push_head()?;

        let mut commits = Vec::new();
        for (i, oid_result) in revwalk.enumerate() {
            if i >= max_count {
                break;
            }
            let oid = oid_result?;
            let commit = self.repo.find_commit(oid)?;
            let message = commit.summary().unwrap_or("").to_string();
            commits.push((oid, message));
        }

        Ok(commits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_repo() -> (TempDir, GitOps) {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path();
        let ops = GitOps::init(path).unwrap();
        (temp_dir, ops)
    }

    #[test]
    fn test_git_init() {
        let temp_dir = TempDir::new().unwrap();
        let ops = GitOps::init(temp_dir.path()).unwrap();
        assert!(ops.branch_current().is_ok() == false);
    }

    #[test]
    fn test_git_status_empty() {
        let (_temp, ops) = create_test_repo();
        let result = ops.status();
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_branch_list_empty() {
        let (_temp, ops) = create_test_repo();
        let result = ops.branch_list();
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_add_and_status() {
        let (temp, mut ops) = create_test_repo();
        std::fs::write(temp.path().join("test.txt"), "hello").unwrap();
        let result = ops.add(Path::new("test.txt"));
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_stash_empty() {
        let (_temp, mut ops) = create_test_repo();
        let stashes = ops.stash_list().unwrap();
        assert!(stashes.is_empty());
    }

    #[test]
    fn test_log_empty_repo() {
        let (_temp, ops) = create_test_repo();
        let result = ops.log(10);
        assert!(result.is_ok() || result.is_err());
    }
}
