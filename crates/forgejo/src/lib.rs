//! A Forgejo as a forge (ADR 40): its REST API, acting with one access token.
//!
//! `repo` is always a repository's whole name, `host/owner/name`; a method given one on another host fails rather than
//! asking this Forgejo about it.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sloppod_contracts::forge::{
    Comparison, Forge, Issue, IssueChange, NewPull, Pull, PullChange, PullStatus, RunHead, RunRef,
};
use sloppod_contracts::{Manifest, Result};
use sloppod_protocol::link::GitIdentity;

/// A Forgejo, acted on as the account its token is of.
pub struct Forgejo {
    host: String,
    /// `https://<host>`; a fake one's address in tests.
    base: String,
    token: String,
    login: String,
    http: reqwest::Client,
}

/// What a token is found to be when it's added or read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    pub login: String,
    pub user_id: Option<u64>,
    /// Whole names (`host/owner/name`), as the Forgejo spells them.
    pub repositories: Vec<String>,
    /// Those of them the token can push to.
    pub writable: Vec<String>,
    /// It reaches more than were listed.
    pub more_repositories: bool,
    pub version: String,
}

impl Forgejo {
    pub fn new(host: &str, token: String, login: String) -> anyhow::Result<Self> {
        Self::with_base(&format!("https://{host}"), host, token, login)
    }

    /// One whose requests go to `base` in place of `https://<host>`: a fake one, for tests.
    pub fn with_base(base: &str, host: &str, token: String, login: String) -> anyhow::Result<Self> {
        let _ = (base, host, token, login);
        todo!()
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn login(&self) -> &str {
        &self.login
    }

    /// The `Authorization` header git's requests carry.
    pub fn git_authorization(&self) -> String {
        todo!()
    }

    /// The `Authorization` header the API's requests carry.
    pub fn api_authorization(&self) -> String {
        todo!()
    }

    /// Who commits made as this account are by.
    pub async fn identity(&self) -> anyhow::Result<GitIdentity> {
        todo!()
    }

    /// Asks what `token` is. `Ok(Err(_))` is the Forgejo refusing it, or not being one, with a reason for the user.
    /// A token limited to repositories can't read whose it is or list what it reaches, so `login` and `repositories`
    /// (`owner/name` or whole names) are what the user says of them, each repository checked; with neither, both are
    /// read from the Forgejo.
    pub async fn inspect(
        base: &str,
        host: &str,
        token: &str,
        login: Option<&str>,
        repositories: &[String],
    ) -> anyhow::Result<std::result::Result<TokenInfo, String>> {
        let _ = (base, host, token, login, repositories);
        todo!()
    }
}

#[async_trait]
impl Forge for Forgejo {
    fn manifest(&self) -> Manifest {
        Manifest::builtin("forgejo")
    }

    async fn default_branch(&self, _repo: &str) -> Result<String> {
        todo!()
    }

    async fn branch_sha(&self, _repo: &str, _branch: &str) -> Result<String> {
        todo!()
    }

    async fn branch_exists(&self, _repo: &str, _branch: &str) -> Result<bool> {
        todo!()
    }

    async fn compare(&self, _repo: &str, _base: &str, _head: &str) -> Result<Option<Comparison>> {
        todo!()
    }

    async fn changed_paths(
        &self,
        _repo: &str,
        _base: &str,
        _head: &str,
    ) -> Result<Option<Vec<String>>> {
        todo!()
    }

    async fn open_pull_base(
        &self,
        _repo: &str,
        _branch: &str,
        _pull: Option<u64>,
    ) -> Result<Option<String>> {
        todo!()
    }

    async fn descends_from(
        &self,
        _repo: &str,
        _ancestor: &str,
        _commit: &str,
    ) -> Result<Option<bool>> {
        todo!()
    }
}

/// What proposals, following and events use (ADR 40, steps 3 and 4).
impl Forgejo {
    pub async fn pull(&self, _repo: &str, _number: u64) -> Result<Pull> {
        todo!()
    }

    /// The open pull requests whose head is `branch` of `repo` itself, not a fork's of the same name.
    pub async fn open_pulls_from(&self, _repo: &str, _branch: &str) -> Result<Vec<Pull>> {
        todo!()
    }

    /// Its checks, reviews and whether it merges, in one reading.
    pub async fn pull_status(&self, _repo: &str, _number: u64) -> Result<PullStatus> {
        todo!()
    }

    pub async fn create_pull(&self, _repo: &str, _pull: &NewPull) -> Result<Pull> {
        todo!()
    }

    pub async fn update_pull(&self, _repo: &str, _number: u64, _change: &PullChange) -> Result<()> {
        todo!()
    }

    /// Schedules the merge of `number` for when its checks succeed, having checked that its head is `sha`. The Forgejo
    /// doesn't hold it to that commit: whoever lets a push to its branch through cancels it first
    /// ([`Forgejo::cancel_auto_merge`]).
    pub async fn schedule_merge(&self, _repo: &str, _number: u64, _sha: &str) -> Result<()> {
        todo!()
    }

    /// Cancels the scheduled merge of every open pull request from `branch` of `repo`: the ones that had one.
    pub async fn cancel_auto_merge(&self, _repo: &str, _branch: &str) -> Result<Vec<u64>> {
        todo!()
    }

    /// Cancels the scheduled merge of one pull request; whether it had one.
    pub async fn cancel_merge(&self, _repo: &str, _number: u64) -> Result<bool> {
        todo!()
    }

    pub async fn issue(&self, _repo: &str, _number: u64) -> Result<Issue> {
        todo!()
    }

    pub async fn open_issues(&self, _repo: &str) -> Result<Vec<Issue>> {
        todo!()
    }

    /// Issues, not pull requests, updated since `since`, open or closed.
    pub async fn issues_since(&self, _repo: &str, _since: DateTime<Utc>) -> Result<Vec<Issue>> {
        todo!()
    }

    pub async fn create_issue(
        &self,
        _repo: &str,
        _title: &str,
        _body: &str,
        _labels: &[String],
    ) -> Result<Issue> {
        todo!()
    }

    /// Changes an issue, or a pull request's issue half (labels, comments share its number).
    pub async fn update_issue(
        &self,
        _repo: &str,
        _number: u64,
        _change: &IssueChange,
    ) -> Result<()> {
        todo!()
    }

    pub async fn comment(&self, _repo: &str, _number: u64, _body: &str) -> Result<()> {
        todo!()
    }

    pub async fn comments(&self, _repo: &str, _number: u64) -> Result<Vec<String>> {
        todo!()
    }

    /// Which branch and commit a workflow run, or the run a job is of, ran on; none when there's no such run.
    pub async fn run_head(&self, _repo: &str, _run: RunRef) -> Result<Option<RunHead>> {
        todo!()
    }
}
