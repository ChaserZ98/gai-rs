use std::{error::Error, fmt::Display, path::PathBuf};

#[derive(Debug, Clone)]
pub struct ChangeSummary {
    pub branch_name: String,
    pub last_commit_message: Option<String>,
    pub file_changes: FileChanges,
}

impl Display for ChangeSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Branch: {}", self.branch_name)?;
        if let Some(msg) = &self.last_commit_message {
            writeln!(f, "Last commit message: {}", msg)?;
        }

        writeln!(f, "{}", self.file_changes)?;

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct FileChanges {
    pub count: usize,
    pub insertions: usize,
    pub deletions: usize,
    pub file_diffs: Vec<FileDiff>,
}

impl Display for FileChanges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "Change summary: {} files changed, {} insertions(+), {} deletions(-)",
            self.count, self.insertions, self.deletions
        )?;
        let mut files_list = String::new();
        let mut patches = String::new();

        for diff in self.file_diffs.iter() {
            files_list.push_str(&format!("{}\n", diff.summary_header()));
            patches.push_str(&format!("{}\n", diff.patch()));
        }

        writeln!(f, "{}", files_list)?;
        write!(f, "{}", patches)?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum FileDiff {
    Added {
        new_path: PathBuf,
        patch: String,
    },
    Modified {
        new_path: PathBuf,
        old_path: PathBuf,
        patch: String,
    },
    Deleted {
        old_path: PathBuf,
        patch: String,
    },
}

impl FileDiff {
    pub fn patch(&self) -> &String {
        match self {
            FileDiff::Added { patch, .. }
            | FileDiff::Modified { patch, .. }
            | FileDiff::Deleted { patch, .. } => patch,
        }
    }
    pub fn patch_mut(&mut self) -> &mut String {
        match self {
            FileDiff::Added { patch, .. }
            | FileDiff::Modified { patch, .. }
            | FileDiff::Deleted { patch, .. } => patch,
        }
    }
    fn header_type_string(&self) -> String {
        match self {
            Self::Added { .. } => String::from("[Added]"),
            Self::Modified { .. } => String::from("[Modified]"),
            Self::Deleted { .. } => String::from("[Deleted]"),
        }
    }
    fn header_value_string(&self) -> String {
        match self {
            Self::Added { new_path, .. } => new_path.display().to_string(),
            Self::Modified {
                new_path, old_path, ..
            } => {
                if new_path != old_path {
                    format!("{} -> {}", old_path.display(), new_path.display())
                } else {
                    new_path.display().to_string()
                }
            }
            Self::Deleted { old_path, .. } => old_path.display().to_string(),
        }
    }
    pub fn summary_header(&self) -> String {
        format!(
            "{}\t{}",
            self.header_type_string(),
            self.header_value_string()
        )
    }
    pub fn is_added(&self) -> bool {
        matches!(self, Self::Added { .. })
    }
    pub fn is_modified(&self) -> bool {
        matches!(self, Self::Modified { .. })
    }
    pub fn is_deleted(&self) -> bool {
        matches!(self, Self::Deleted { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitId {
    inner: String,
}

impl CommitId {
    pub fn new(id: impl AsRef<str>) -> Self {
        let id = id.as_ref();
        Self {
            inner: String::from(id),
        }
    }
}

impl Display for CommitId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.inner)
    }
}

pub trait IntoVCSError<T> {
    fn infra_context(self, message: impl Into<String>) -> Result<T, VCSError>;
}

impl<T, E> IntoVCSError<T> for Result<T, E>
where
    E: Error + Send + Sync + 'static,
{
    fn infra_context(self, message: impl Into<String>) -> Result<T, VCSError> {
        self.map_err(|e| VCSError::Infra {
            message: message.into(),
            source: e.into(),
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VCSError {
    #[error("{message}")]
    Infra {
        message: String,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
}

#[async_trait::async_trait]
pub trait VCS {
    async fn is_repo(&self) -> Result<bool, VCSError>;
    async fn summarize_change(&self) -> Result<Option<ChangeSummary>, VCSError>;
    async fn stage_change(&self) -> Result<(), VCSError>;
    async fn commit(&self, message: &str) -> Result<CommitId, VCSError>;
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    use rstest::{fixture, rstest};

    #[fixture]
    fn new_path() -> PathBuf {
        PathBuf::from("test")
    }
    #[fixture]
    fn old_path() -> PathBuf {
        PathBuf::from("old_test")
    }
    #[fixture]
    fn patch() -> String {
        String::from("test")
    }
    #[fixture]
    fn file_diff_added(new_path: PathBuf, patch: String) -> FileDiff {
        FileDiff::Added { new_path, patch }
    }
    #[fixture]
    fn file_diff_modified_same_path(new_path: PathBuf, patch: String) -> FileDiff {
        let old_path = new_path.clone();
        FileDiff::Modified {
            new_path,
            old_path,
            patch,
        }
    }
    #[fixture]
    fn file_diff_modified_different_path(
        new_path: PathBuf,
        old_path: PathBuf,
        patch: String,
    ) -> FileDiff {
        FileDiff::Modified {
            new_path,
            old_path,
            patch,
        }
    }
    #[fixture]
    fn file_diff_deleted(old_path: PathBuf, patch: String) -> FileDiff {
        FileDiff::Deleted { old_path, patch }
    }

    mod commit_id {
        use super::*;

        #[test]
        fn test_new() {
            let id = CommitId::new("test");
            assert_eq!(id.inner, "test");
        }

        #[test]
        fn test_display() {
            let id = CommitId::new("test");
            assert_eq!(id.to_string(), "test");
        }
    }
    mod file_diff_patch {
        use super::*;

        #[rstest]
        #[test]
        fn test_file_diff_added(#[from(file_diff_added)] diff: FileDiff, patch: String) {
            let value = diff.patch();
            let target = &patch;
            assert_eq!(
                value, target,
                "patch should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified(
            #[from(file_diff_modified_same_path)] diff: FileDiff,
            patch: String,
        ) {
            let value = diff.patch();
            let target = &patch;
            assert_eq!(
                value, target,
                "patch should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_deleted(#[from(file_diff_deleted)] diff: FileDiff, patch: String) {
            let value = diff.patch();
            let target = &patch;
            assert_eq!(
                value, target,
                "patch should be {} instead of {}",
                target, value
            );
        }
    }
    mod file_diff_patch_mut {
        use super::*;

        #[rstest]
        #[test]
        fn test_file_diff_added(#[from(file_diff_added)] mut diff: FileDiff, patch: String) {
            let diff_patch = diff.patch_mut();
            assert_eq!(
                *diff_patch, patch,
                "patch should be {} instead of {}",
                patch, *diff_patch
            );

            let new_patch = String::from("new_patch");
            *diff_patch = new_patch.clone();
            assert_eq!(
                *diff_patch, new_patch,
                "patch should be {} instead of {}",
                new_patch, *diff_patch
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified(
            #[from(file_diff_modified_same_path)] mut diff: FileDiff,
            patch: String,
        ) {
            let diff_patch = diff.patch_mut();
            assert_eq!(
                *diff_patch, patch,
                "patch should be {} instead of {}",
                patch, *diff_patch
            );

            let new_patch = String::from("new_patch");
            *diff_patch = new_patch.clone();
            assert_eq!(
                *diff_patch, new_patch,
                "patch should be {} instead of {}",
                new_patch, *diff_patch
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_deleted(#[from(file_diff_deleted)] mut diff: FileDiff, patch: String) {
            let diff_patch = diff.patch_mut();
            assert_eq!(
                *diff_patch, patch,
                "patch should be {} instead of {}",
                patch, *diff_patch
            );

            let new_patch = String::from("new_patch");
            *diff_patch = new_patch.clone();
            assert_eq!(
                *diff_patch, new_patch,
                "patch should be {} instead of {}",
                new_patch, *diff_patch
            );
        }
    }
    mod file_diff_is_fn {
        use super::*;

        #[rstest]
        #[test]
        fn test_file_diff_added(#[from(file_diff_added)] diff: FileDiff) {
            assert!(diff.is_added(), "FileDiff::Added should be Added");
            assert!(
                !diff.is_modified(),
                "FileDiff::Added should not be Modified"
            );
            assert!(!diff.is_deleted(), "FileDiff::Added should not be Deleted");
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified(#[from(file_diff_modified_same_path)] diff: FileDiff) {
            assert!(!diff.is_added(), "FileDiff::Modified should not be Added");
            assert!(diff.is_modified(), "FileDiff::Modified should be Modified");
            assert!(
                !diff.is_deleted(),
                "FileDiff::Modified should not be Deleted"
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_deleted(#[from(file_diff_deleted)] diff: FileDiff) {
            assert!(!diff.is_added(), "FileDiff::Deleted should not be Added");
            assert!(
                !diff.is_modified(),
                "FileDiff::Deleted should not be Modified"
            );
        }
    }
    mod file_diff_header_type_string {
        use super::*;

        #[rstest]
        #[test]
        fn test_file_diff_added(#[from(file_diff_added)] diff: FileDiff) {
            assert_eq!(
                diff.header_type_string(),
                "[Added]",
                "FileDiff::Added header type string should be [Added]"
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified(#[from(file_diff_modified_same_path)] diff: FileDiff) {
            assert_eq!(
                diff.header_type_string(),
                "[Modified]",
                "FileDiff::Modified header type string should be [Modified]"
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_deleted(#[from(file_diff_deleted)] diff: FileDiff) {
            assert_eq!(
                diff.header_type_string(),
                "[Deleted]",
                "FileDiff::Deleted header type string should be [Deleted]"
            );
        }
    }
    mod file_diff_header_value_string {

        use super::*;

        #[rstest]
        #[test]
        fn test_file_diff_added(#[from(file_diff_added)] diff: FileDiff, new_path: PathBuf) {
            let value = diff.header_value_string();
            let target = new_path.display().to_string();
            assert_eq!(
                value, target,
                "header value string should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified_same_path(
            #[from(file_diff_modified_same_path)] diff: FileDiff,
            new_path: PathBuf,
        ) {
            let value = diff.header_value_string();
            let target = new_path.to_string_lossy();
            assert_eq!(
                value, target,
                "header value string should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified_different_path(
            #[from(file_diff_modified_different_path)] diff: FileDiff,
            new_path: PathBuf,
            old_path: PathBuf,
        ) {
            let value = diff.header_value_string();
            let target = format!("{} -> {}", old_path.display(), new_path.display());
            assert_eq!(
                value, target,
                "header value string should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_deleted(#[from(file_diff_deleted)] diff: FileDiff, old_path: PathBuf) {
            let value = diff.header_value_string();
            let target = old_path.to_string_lossy();
            assert_eq!(
                value, target,
                "header value string should be {} instead of {}",
                target, value
            );
        }
    }
    mod file_diff_summary_header {
        use super::*;

        #[rstest]
        #[test]
        fn test_file_diff_added(#[from(file_diff_added)] diff: FileDiff, new_path: PathBuf) {
            let value = diff.summary_header();
            let target = format!("{}\t{}", diff.header_type_string(), new_path.display());
            assert_eq!(
                value, target,
                "summary header should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified_same_path(
            #[from(file_diff_modified_same_path)] diff: FileDiff,
            new_path: PathBuf,
        ) {
            let value = diff.summary_header();
            let target = format!("{}\t{}", diff.header_type_string(), new_path.display());
            assert_eq!(
                value, target,
                "summary header should be {} instead of {}",
                target, value
            );
        }

        #[rstest]
        #[test]
        fn test_file_diff_modified_different_path(
            #[from(file_diff_modified_different_path)] diff: FileDiff,
            new_path: PathBuf,
            old_path: PathBuf,
        ) {
            let value = diff.summary_header();
            let target = format!(
                "{}\t{} -> {}",
                diff.header_type_string(),
                old_path.display(),
                new_path.display()
            );
            assert_eq!(
                value, target,
                "summary header should be {} instead of {}",
                target, value
            );
        }
    }
    mod file_changes_display {

        use super::*;

        #[rstest]
        #[test]
        fn test_display() {
            let count = 1;
            let insertions = 2;
            let deletions = 3;
            let file_diff = FileDiff::Added {
                new_path: PathBuf::from("test"),
                patch: String::from("test"),
            };

            let changes = FileChanges {
                count,
                insertions,
                deletions,
                file_diffs: vec![file_diff.clone()],
            };

            let mut target = String::new();
            target.push_str(&format!(
                "Change summary: {} files changed, {} insertions(+), {} deletions(-)\n",
                count, insertions, deletions
            ));
            target.push_str(&format!("{}\n", file_diff.summary_header()));
            target.push('\n');
            target.push_str(&format!("{}\n", file_diff.patch()));

            assert_eq!(changes.to_string(), target, "display mismatch");
        }
    }
    mod change_summary_display {
        use super::*;

        #[rstest]
        #[test]
        fn test_display() {
            let count = 1;
            let insertions = 2;
            let deletions = 3;
            let file_diff = FileDiff::Added {
                new_path: PathBuf::from("test"),
                patch: String::from("test"),
            };
            let file_changes = FileChanges {
                count,
                insertions,
                deletions,
                file_diffs: vec![file_diff.clone()],
            };
            let branch_name = String::from("main");
            let last_commit_message = Some(String::from("test commit"));
            let change_summary = ChangeSummary {
                branch_name: branch_name.clone(),
                last_commit_message: last_commit_message.clone(),
                file_changes: file_changes.clone(),
            };

            let mut target = String::new();
            target.push_str(&format!("Branch: {}\n", branch_name));
            if let Some(message) = last_commit_message {
                target.push_str(&format!("Last commit message: {}\n", message));
            }
            target.push_str(&format!("{}\n", file_changes));

            assert_eq!(change_summary.to_string(), target, "display mismatch");
        }
    }
}
