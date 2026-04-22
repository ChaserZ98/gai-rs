use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use anyhow::Result;
use git2::{Delta, DiffOptions, ErrorCode, IndexAddOption, Repository, Status};

use crate::domain::{ChangeSummary, CommitId, FileChanges, FileDiff, IntoVCSError, VCS, VCSError};

#[derive(Debug, thiserror::Error)]
pub enum LocalGitVCSError {
    #[error("{message}")]
    Git2 {
        message: String,
        #[source]
        source: git2::Error,
    },
    #[error("branch name is not valid utf8")]
    BranchNameNotValidUtf8,
}

pub trait IntoLocalGitVCSError<T> {
    fn git2_context(self, message: impl Into<String>) -> Result<T, LocalGitVCSError>;
}

impl<T> IntoLocalGitVCSError<T> for Result<T, git2::Error> {
    fn git2_context(self, message: impl Into<String>) -> Result<T, LocalGitVCSError> {
        self.map_err(|e| LocalGitVCSError::Git2 {
            message: message.into(),
            source: e,
        })
    }
}

pub struct LocalGitVCS {
    repo_path: PathBuf,
}

impl LocalGitVCS {
    pub fn new(repo_path: impl AsRef<Path>) -> Self {
        let repo_path = repo_path.as_ref().to_path_buf();
        Self { repo_path }
    }
    fn get_branch_name(repo: &Repository) -> Result<Option<String>, LocalGitVCSError> {
        let head = match repo.head() {
            Ok(head) => Ok(head),
            Err(e) => {
                if e.code() == ErrorCode::UnbornBranch {
                    return Ok(None);
                }
                Err(e)
            }
        }
        .git2_context("failed to get head")?;

        let branch_name = head
            .shorthand()
            .ok_or(LocalGitVCSError::BranchNameNotValidUtf8)?
            .to_string();

        Ok(Some(branch_name))
    }
    fn get_last_commit_message(repo: &Repository) -> Option<String> {
        let last_commit = repo.head().ok().and_then(|h| h.peel_to_commit().ok());

        last_commit.and_then(|c| c.summary().map(|s| s.to_string()))
    }
    fn get_file_changes(repo: &Repository) -> Result<Option<FileChanges>, LocalGitVCSError> {
        let head_tree = repo.head().ok().and_then(|h| h.peel_to_tree().ok());

        let mut opts = DiffOptions::new();
        let diff = repo
            .diff_tree_to_index(head_tree.as_ref(), None, Some(&mut opts))
            .git2_context("failed to get diff")?;

        let stats = diff.stats().git2_context("failed to get diff stats")?;

        let count = stats.files_changed();
        let insertions = stats.insertions();
        let deletions = stats.deletions();

        if count == 0 {
            return Ok(None);
        }

        let mut files = HashMap::new();

        diff.print(git2::DiffFormat::Patch, |delta, _hunk, line| {
            let file_diff = match delta.status() {
                Delta::Added => {
                    let path = delta.new_file().path().unwrap().to_path_buf();
                    files.entry(path.clone()).or_insert(FileDiff::Added {
                        new_path: path,
                        patch: String::new(),
                    })
                }
                Delta::Deleted => {
                    let path = delta.old_file().path().unwrap().to_path_buf();
                    files.entry(path.clone()).or_insert(FileDiff::Deleted {
                        old_path: path,
                        patch: String::new(),
                    })
                }
                Delta::Modified => {
                    let new_path = delta.new_file().path().unwrap().to_path_buf();
                    let old_path = delta.old_file().path().unwrap().to_path_buf();
                    files.entry(new_path.clone()).or_insert(FileDiff::Modified {
                        new_path,
                        old_path,
                        patch: String::new(),
                    })
                }
                _ => return true,
            };

            let origin = line.origin();
            match origin {
                '+' | '-' | ' ' => {
                    let content = String::from_utf8_lossy(line.content());
                    file_diff.patch_mut().push(origin);
                    file_diff.patch_mut().push_str(&content);
                }
                'F' | 'H' => {
                    let content = String::from_utf8_lossy(line.content());
                    file_diff.patch_mut().push_str(&content);
                }
                _ => {}
            };
            true
        })
        .git2_context("error while executing diff print callback")?;

        let mut file_diffs = files.into_values().collect::<Vec<_>>();
        file_diffs.sort_by_key(|f| match f {
            FileDiff::Added { new_path, .. } => (0, new_path.to_string_lossy().into_owned()),
            FileDiff::Deleted { old_path, .. } => (1, old_path.to_string_lossy().into_owned()),
            FileDiff::Modified { new_path, .. } => (2, new_path.to_string_lossy().into_owned()),
        });
        let res = FileChanges {
            count,
            insertions,
            deletions,
            file_diffs,
        };

        Ok(Some(res))
    }
}

#[async_trait::async_trait]
impl VCS for LocalGitVCS {
    async fn is_repo(&self) -> Result<bool, VCSError> {
        let res = Repository::discover(&self.repo_path).is_ok();
        Ok(res)
    }
    async fn stage_change(&self) -> Result<(), VCSError> {
        let repo = Repository::open(&self.repo_path).infra_context("failed to open git repo")?;
        let mut index = repo
            .index()
            .infra_context("failed to add files to git index")?;
        index
            .add_all(["*"].iter(), IndexAddOption::DEFAULT, None)
            .infra_context("failed to add all files to git index")?;
        index.write().infra_context("failed to write git index")?;

        Ok(())
    }
    async fn summarize_change(&self) -> Result<Option<ChangeSummary>, VCSError> {
        let repo = Repository::open(&self.repo_path).infra_context("failed to open git repo")?;

        let branch_name = Self::get_branch_name(&repo)
            .infra_context("failed to get branch name")?
            .unwrap_or(String::from("main"));

        let last_commit_message = Self::get_last_commit_message(&repo);
        let file_changes =
            Self::get_file_changes(&repo).infra_context("failed to get file changes")?;

        // If there are no staged changes and no files changed in the diff, return None
        if file_changes.is_none() {
            return Ok(None);
        }

        let file_changes = file_changes.unwrap();

        let change_summary = ChangeSummary {
            branch_name,
            last_commit_message,
            file_changes,
        };

        Ok(Some(change_summary))
    }
    async fn commit(&self, message: &str) -> Result<CommitId, VCSError> {
        let repo = Repository::open(&self.repo_path).infra_context("failed to open git repo")?;

        let statuses = repo.statuses(None).infra_context("failed to get status")?;

        let has_staged_change = statuses.iter().any(|entry| {
            entry.status().intersects(
                Status::INDEX_NEW
                    | Status::INDEX_MODIFIED
                    | Status::INDEX_DELETED
                    | Status::INDEX_RENAMED
                    | Status::INDEX_TYPECHANGE,
            )
        });

        if !has_staged_change {
            return Err(VCSError::Infra {
                message: "no changes to commit".to_string(),
                source: "no changes to commit".into(),
            });
        }

        let mut index = repo.index().infra_context("failed to get git index")?;

        let tree_oid = index.write_tree().infra_context("failed to write tree")?;
        let tree = repo
            .find_tree(tree_oid)
            .infra_context("failed to find tree")?;

        let signature = repo.signature().infra_context("failed to get signature")?;

        let parents = match repo.head().ok().and_then(|head| head.peel_to_commit().ok()) {
            Some(parent) => vec![parent],
            None => vec![],
        };

        let parent_refs = parents.iter().collect::<Vec<_>>();

        let commit_id = repo
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                message,
                &tree,
                &parent_refs,
            )
            .infra_context("failed to create commit")?;

        Ok(CommitId::new(commit_id.to_string()))
    }
}
