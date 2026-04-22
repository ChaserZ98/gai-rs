use std::{
    fs::{self, File},
    io::Write,
    process::Command,
};

use anyhow::{Context, Result, ensure};
use gai_rs::{
    domain::{CommitId, VCS, VCSError},
    infra::vcs::LocalGitVCS,
};
use rstest::{fixture, rstest};
use tempfile::TempDir;

pub struct NonRepo {
    pub temp_dir: TempDir,
}

pub struct Commit {
    pub id: CommitId,
    pub message: String,
}

pub struct LocalGitRepo {
    pub temp_dir: TempDir,
}

impl LocalGitRepo {
    pub fn try_init() -> Result<Self> {
        let temp_dir = tempfile::tempdir().context("failed to create temp dir")?;
        let output = Command::new("git")
            .arg("init")
            .current_dir(temp_dir.path())
            .output()
            .context("failed to run git init")?;

        ensure!(output.status.success(), "git init failed");

        let res = Self { temp_dir };

        Ok(res)
    }
    pub fn create_new_file(&self, file_name: &str, content: &str) -> Result<()> {
        let path = self.temp_dir.path().join(file_name);
        let mut new_file = File::create(path).context("failed to create new file")?;
        new_file
            .write_all(content.as_bytes())
            .context("failed to write to new file")?;

        Ok(())
    }
    pub fn delete_file(&self, file_name: &str) -> Result<()> {
        let path = self.temp_dir.path().join(file_name);
        std::fs::remove_file(path).context("failed to delete file")?;
        Ok(())
    }
    pub fn update_file(&self, file_name: &str, content: &str) -> Result<()> {
        let path = self.temp_dir.path().join(file_name);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .open(path)
            .context("failed to open file")?;
        file.write_all(content.as_bytes())
            .context("failed to write to file")?;
        Ok(())
    }
    pub fn stage_change(&self) -> Result<()> {
        let output = Command::new("git")
            .args(["add", "."])
            .current_dir(self.temp_dir.path())
            .output()
            .context("failed to run git add")?;

        ensure!(output.status.success(), "git add failed");

        Ok(())
    }
    pub fn commit(&self, message: impl AsRef<str>) -> Result<()> {
        let message = message.as_ref();
        let output = Command::new("git")
            .args(["commit", "-m", message])
            .current_dir(self.temp_dir.path())
            .output()
            .context("failed to run git commit")?;

        ensure!(output.status.success(), "git commit failed");

        Ok(())
    }
    pub fn get_diff_files(&self) -> Result<Vec<String>> {
        let output = Command::new("git")
            .args(["diff", "--cached", "--name-only"])
            .current_dir(self.temp_dir.path())
            .output()
            .context("failed to run git diff")?;

        ensure!(output.status.success(), "git diff failed");

        let diff_files = String::from_utf8(output.stdout)
            .context("failed to parse git diff output")?
            .lines()
            .map(|s| s.to_string())
            .collect();

        Ok(diff_files)
    }
    pub fn get_last_commit(&self) -> Result<Commit> {
        let commit_message = self
            .get_last_commit_message()
            .context("failed to get last commit message")?;
        let commit_id = self
            .get_last_commit_id()
            .context("failed to get last commmit id")?;

        Ok(Commit {
            id: commit_id,
            message: commit_message,
        })
    }
    fn get_last_commit_message(&self) -> Result<String> {
        let output = Command::new("git")
            .args(["log", "-1", "--pretty=%B"])
            .current_dir(self.temp_dir.path())
            .output()
            .context("failed to run git log")?;

        ensure!(output.status.success(), "git log failed");

        let commit_message =
            String::from_utf8(output.stdout).context("failed to parse git log output")?;

        Ok(commit_message.trim_end().to_string())
    }
    fn get_last_commit_id(&self) -> Result<CommitId> {
        let output = Command::new("git")
            .args(["log", "-1", "--pretty=%H"])
            .current_dir(self.temp_dir.path())
            .output()
            .context("failed to run git log")?;

        ensure!(output.status.success(), "git log failed");

        let commit_id =
            String::from_utf8(output.stdout).context("failed to parse git log output")?;

        let res = CommitId::new(commit_id.trim_end());
        Ok(res)
    }
}

pub struct NewFile {
    path: String,
    content: String,
}

pub struct CommitedFile {
    path: String,
    content: String,
    commit_message: String,
}

#[fixture]
pub fn new_file(
    #[default("new_file.txt")] path: &str,
    #[default("Hello, world!")] content: &str,
) -> NewFile {
    NewFile {
        path: path.to_string(),
        content: content.to_string(),
    }
}

#[fixture]
pub fn local_git_non_repo() -> NonRepo {
    let temp_dir = tempfile::tempdir()
        .context("failed to create temp dir")
        .unwrap();

    NonRepo { temp_dir }
}

#[fixture]
pub fn local_git_repo() -> LocalGitRepo {
    LocalGitRepo::try_init()
        .context("failed to create local git repo")
        .unwrap()
}

#[fixture]
pub fn local_git_repo_with_one_commit_and_no_change(
    local_git_repo: LocalGitRepo,
    #[from(commited_file_1)] file1: CommitedFile,
    #[from(commited_file_2)] file2: CommitedFile,
) -> LocalGitRepo {
    local_git_repo
        .create_new_file(&file1.path, &file1.content)
        .context("failed to create new file")
        .unwrap();
    local_git_repo
        .create_new_file(&file2.path, &file2.content)
        .context("failed to create new file")
        .unwrap();
    local_git_repo
        .stage_change()
        .context("failed to stage change")
        .unwrap();
    local_git_repo
        .commit(file1.commit_message)
        .context("failed to commit file")
        .unwrap();
    local_git_repo
}

#[fixture]
pub fn local_git_repo_with_no_commit_and_one_change(
    #[from(local_git_repo)] repo: LocalGitRepo,
    new_file: NewFile,
) -> LocalGitRepo {
    repo.create_new_file(&new_file.path, &new_file.content)
        .context("failed to create new file")
        .unwrap();
    repo.stage_change()
        .context("failed to stage change")
        .unwrap();
    repo
}

#[fixture]
pub fn old_commit_message() -> String {
    String::from("old commit message")
}

#[fixture]
pub fn new_commit_message() -> String {
    String::from("new commit message")
}

#[fixture]
pub fn commited_file_1(old_commit_message: String) -> CommitedFile {
    CommitedFile {
        path: String::from("old_file1.txt"),
        content: String::from("old file 1 content"),
        commit_message: old_commit_message,
    }
}

#[fixture]
pub fn modified_file_1(new_commit_message: String) -> CommitedFile {
    CommitedFile {
        path: String::from("old_file1.txt"),
        content: String::from("new old file 1 content"),
        commit_message: new_commit_message,
    }
}

#[fixture]
pub fn commited_file_2(old_commit_message: String) -> CommitedFile {
    CommitedFile {
        path: String::from("old_file2.txt"),
        content: String::from("old file 2 content"),
        commit_message: old_commit_message,
    }
}

#[fixture]
pub fn local_git_repo_with_one_commit_and_one_change(
    #[from(local_git_repo)] repo: LocalGitRepo,
    #[from(commited_file_1)] file1: CommitedFile,
    #[from(commited_file_2)] file2: CommitedFile,
    new_file: NewFile,
) -> LocalGitRepo {
    repo.create_new_file(&file1.path, &file1.content)
        .context("failed to create new file")
        .unwrap();
    repo.create_new_file(&file2.path, &file2.content)
        .context("failed to create new file")
        .unwrap();
    repo.stage_change()
        .context("failed to stage change")
        .unwrap();
    repo.commit(file1.commit_message)
        .context("failed to commit file")
        .unwrap();
    repo.create_new_file(&new_file.path, &new_file.content)
        .context("failed to create new file")
        .unwrap();
    repo.stage_change()
        .context("failed to stage change")
        .unwrap();
    repo
}

#[fixture]
pub fn local_git_with_one_commit_and_multiple_changes(
    #[from(local_git_repo)] repo: LocalGitRepo,
    #[from(commited_file_1)] file1: CommitedFile,
    #[from(modified_file_1)] modified_file1: CommitedFile,
    #[from(commited_file_2)] file2: CommitedFile,
    #[from(new_file)] new_file: NewFile,
) -> LocalGitRepo {
    // create commited files
    repo.create_new_file(&file1.path, &file1.content)
        .context("failed to create new file")
        .unwrap();
    repo.create_new_file(&file2.path, &file2.content)
        .context("failed to create new file")
        .unwrap();
    repo.stage_change()
        .context("failed to stage change")
        .unwrap();
    repo.commit(file1.commit_message)
        .context("failed to commit file")
        .unwrap();
    // create one new file, update file1 with new content, delete file2
    repo.create_new_file(&new_file.path, &new_file.content)
        .context("failed to create new file")
        .unwrap();
    repo.update_file(&modified_file1.path, &modified_file1.content)
        .context("failed to modify file1 content")
        .unwrap();
    repo.delete_file(&file2.path)
        .context("failed to delete file2")
        .unwrap();
    repo.stage_change()
        .context("failed to stage change")
        .unwrap();
    repo
}

mod is_repo {
    use super::*;

    #[rstest]
    #[tokio::test]
    async fn test_on_non_repo(#[from(local_git_non_repo)] repo: NonRepo) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let is_repo = local_git_vcs
            .is_repo()
            .await
            .context("is_repo should success")?;
        assert!(!is_repo, "non-repo should not be a vcs repo");

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo(#[from(local_git_repo)] repo: LocalGitRepo) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let is_repo = local_git_vcs
            .is_repo()
            .await
            .context("is_repo should success")?;
        assert!(is_repo, "repo should be a vcs repo");

        Ok(())
    }
}

mod stage_change {

    use super::*;

    #[rstest]
    #[tokio::test]
    async fn test_on_non_repo(#[from(local_git_non_repo)] repo: NonRepo) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let err = local_git_vcs
            .stage_change()
            .await
            .err()
            .context("stage_change should fail")?;
        assert!(matches!(err, VCSError::Infra { .. }));

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_no_change(#[from(local_git_repo)] repo: LocalGitRepo) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let res = local_git_vcs.stage_change().await;
        assert!(res.is_ok(), "stage_change should success");

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_change(#[from(local_git_repo)] repo: LocalGitRepo) -> Result<()> {
        let filename = "new_file.txt";
        let content = "Hello, world!";
        repo.create_new_file(filename, content)
            .context("failed to create new file")?;
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let res = local_git_vcs.stage_change().await;
        assert!(res.is_ok(), "stage_change should success");

        let diff_files = repo.get_diff_files().context("failed to get diff files")?;
        assert_eq!(diff_files.len(), 1, "should be one file staged");
        assert_eq!(
            diff_files[0], filename,
            "staged file should be {} instead of {}",
            filename, diff_files[0]
        );

        Ok(())
    }
}

mod commit {

    use super::*;

    #[rstest]
    #[tokio::test]
    async fn test_on_non_repo(#[from(local_git_non_repo)] repo: NonRepo) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let err = local_git_vcs
            .commit("test commit")
            .await
            .err()
            .context("commit should fail")?;
        assert!(matches!(err, VCSError::Infra { .. }));

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_no_commit_and_no_change(
        #[from(local_git_repo)] repo: LocalGitRepo,
    ) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let err = local_git_vcs
            .commit("test commit")
            .await
            .err()
            .context("commit should fail")?;
        assert!(matches!(err, VCSError::Infra { .. }));

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_one_commit_and_no_change(
        #[from(local_git_repo_with_one_commit_and_no_change)] repo: LocalGitRepo,
    ) -> Result<()> {
        let message = "test commit";
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let err = local_git_vcs
            .commit(message)
            .await
            .err()
            .context("commit should fail")?;
        assert!(matches!(err, VCSError::Infra { .. }));
        let VCSError::Infra {
            message: err_message,
            ..
        } = err;
        assert_eq!(
            err_message, "no changes to commit",
            "commit message should be no changes to commit"
        );

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_no_commit_and_one_change(
        #[from(local_git_repo_with_no_commit_and_one_change)] repo: LocalGitRepo,
    ) -> Result<()> {
        let message = "test commit";
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let commit_id = local_git_vcs
            .commit(message)
            .await
            .context("commit should success")?;
        let last_commit = repo
            .get_last_commit()
            .context("failed to get last commit")?;
        let last_commmit_id = last_commit.id;
        let last_commit_message = last_commit.message;
        assert_eq!(
            commit_id, last_commmit_id,
            "commit id should be {} instead of {}",
            commit_id, last_commmit_id
        );
        assert_eq!(
            last_commit_message, message,
            "commit message should be {} instead of {}",
            message, last_commit_message
        );

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_one_commit_and_one_change(
        #[from(local_git_repo_with_one_commit_and_one_change)] repo: LocalGitRepo,
    ) -> Result<()> {
        let message = "test commit";
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let res = local_git_vcs.commit(message).await;
        assert!(res.is_ok(), "commit should success");
        let last_commit = repo
            .get_last_commit()
            .context("failed to get last commit")?;
        assert_eq!(
            last_commit.message, message,
            "commit message should be {} instead of {}",
            message, last_commit.message
        );

        Ok(())
    }
}

mod summarize_change {
    use super::*;

    #[rstest]
    #[tokio::test]
    async fn test_on_non_repo(#[from(local_git_non_repo)] repo: NonRepo) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let err = local_git_vcs
            .summarize_change()
            .await
            .err()
            .context("summarize_change should fail")?;
        assert!(matches!(err, VCSError::Infra { .. }));

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_no_commit_and_no_change(
        #[from(local_git_repo)] repo: LocalGitRepo,
    ) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let res = local_git_vcs
            .summarize_change()
            .await
            .context("failed to summarize change")?;
        assert!(res.is_none(), "should be no summary");

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_no_commit_and_one_change(
        #[from(local_git_repo_with_no_commit_and_one_change)] repo: LocalGitRepo,
        new_file: NewFile,
    ) -> Result<()> {
        let filename = new_file.path.to_string();
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let summary = local_git_vcs
            .summarize_change()
            .await
            .context("failed to summarize change")?
            .context("there should be a summary")?;

        let target_branch_name = "main";
        let target_last_commit_message = None;

        assert_eq!(
            summary.branch_name, target_branch_name,
            "branch name should be {} instead of {}",
            target_branch_name, summary.branch_name
        );
        assert_eq!(
            summary.last_commit_message, target_last_commit_message,
            "last commit message should be {:?} instead of {:?}",
            target_last_commit_message, summary.last_commit_message
        );
        let file_changes = summary.file_changes;
        let target_count = 1;
        let target_diff_summary = format!("[Added]\t{}", filename);
        assert_eq!(
            file_changes.count, target_count,
            "files changes should be {} instead of {}",
            target_count, file_changes.count
        );
        assert_eq!(
            file_changes.file_diffs.len(),
            target_count,
            "file changes diff length should be {} instead of {}",
            target_count,
            file_changes.file_diffs.len()
        );
        let file_diff = file_changes.file_diffs[0].clone();
        assert!(file_diff.is_added(), "file diff should be added");
        assert_eq!(
            file_diff.summary_header(),
            target_diff_summary,
            "summary should be {} instead of {}",
            target_diff_summary,
            file_diff.summary_header()
        );

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_one_commit_and_no_change(
        #[from(local_git_repo_with_one_commit_and_no_change)] repo: LocalGitRepo,
    ) -> Result<()> {
        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let summary = local_git_vcs
            .summarize_change()
            .await
            .context("failed to summarize change")?;
        assert!(summary.is_none(), "should be no summary");

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_one_commit_and_one_change(
        #[from(local_git_repo_with_one_commit_and_one_change)] repo: LocalGitRepo,
        old_commit_message: String,
        new_file: NewFile,
    ) -> Result<()> {
        let filename = new_file.path.to_string();

        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let summary = local_git_vcs
            .summarize_change()
            .await
            .context("failed to summarize change")?
            .context("there should be a summary")?;

        let target_branch_name = "main";
        let target_last_commit_message = Some(old_commit_message);

        assert_eq!(
            summary.branch_name, target_branch_name,
            "branch name should be {} instead of {}",
            target_branch_name, summary.branch_name
        );
        assert_eq!(
            summary.last_commit_message, target_last_commit_message,
            "last commit message should be {:?} instead of {:?}",
            target_last_commit_message, summary.last_commit_message
        );
        let file_changes = summary.file_changes;
        let target_count = 1;
        let target_diff_summary = format!("[Added]\t{}", filename);
        assert_eq!(
            file_changes.count, target_count,
            "files changes should be {} instead of {}",
            target_count, file_changes.count
        );
        assert_eq!(
            file_changes.file_diffs.len(),
            target_count,
            "file changes diff length should be {} instead of {}",
            target_count,
            file_changes.file_diffs.len()
        );
        let file_diff = file_changes.file_diffs[0].clone();
        assert!(file_diff.is_added(), "file diff should be added");
        assert_eq!(
            file_diff.summary_header(),
            target_diff_summary,
            "summary should be {} instead of {}",
            target_diff_summary,
            file_diff.summary_header()
        );

        Ok(())
    }

    #[rstest]
    #[tokio::test]
    async fn test_on_repo_with_one_commit_and_multiple_changes(
        #[from(local_git_with_one_commit_and_multiple_changes)] repo: LocalGitRepo,
        old_commit_message: String,
        #[from(modified_file_1)] modified_file: CommitedFile,
        #[from(commited_file_2)] deleted_file: CommitedFile,
        new_file: NewFile,
    ) -> Result<()> {
        let new_filename = new_file.path.to_string();

        let local_git_vcs = LocalGitVCS::new(repo.temp_dir.path());
        let summary = local_git_vcs
            .summarize_change()
            .await
            .context("failed to summarize change")?
            .context("there should be a summary")?;

        let target_branch_name = "main";
        let target_last_commit_message = Some(old_commit_message);

        assert_eq!(
            summary.branch_name, target_branch_name,
            "branch name should be {} instead of {}",
            target_branch_name, summary.branch_name
        );
        assert_eq!(
            summary.last_commit_message, target_last_commit_message,
            "last commit message should be {:?} instead of {:?}",
            target_last_commit_message, summary.last_commit_message
        );
        let file_changes = summary.file_changes;
        let target_count = 3;
        assert_eq!(
            file_changes.count, target_count,
            "files changes should be {} instead of {}",
            target_count, file_changes.count
        );
        assert_eq!(
            file_changes.file_diffs.len(),
            target_count,
            "file changes diff length should be {} instead of {}",
            target_count,
            file_changes.file_diffs.len()
        );

        // new file summary
        let target_diff_summary = format!("[Added]\t{}", new_filename);
        let file_diff = file_changes.file_diffs[0].clone();
        assert!(file_diff.is_added(), "file diff should be added");
        assert_eq!(
            file_diff.summary_header(),
            target_diff_summary,
            "summary should be {} instead of {}",
            target_diff_summary,
            file_diff.summary_header()
        );

        // deleted file summary
        let target_diff_summary = format!("[Deleted]\t{}", deleted_file.path);
        let file_diff = file_changes.file_diffs[1].clone();
        assert!(file_diff.is_deleted(), "file diff should be deleted");
        assert_eq!(
            file_diff.summary_header(),
            target_diff_summary,
            "summary should be {} instead of {}",
            target_diff_summary,
            file_diff.summary_header()
        );

        // modified file summary
        let target_diff_summary = format!("[Modified]\t{}", modified_file.path);
        let file_diff = file_changes.file_diffs[2].clone();
        assert!(file_diff.is_modified(), "file diff should be modified");
        assert_eq!(
            file_diff.summary_header(),
            target_diff_summary,
            "summary should be {} instead of {}",
            target_diff_summary,
            file_diff.summary_header()
        );

        Ok(())
    }
}
