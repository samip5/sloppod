//! A Forgejo's access token as one of a user's credentials (ADR 40): what they say of it when they add it, checked,
//! and what it reaches.

use anyhow::Context;
use chrono::Utc;
use serde_json::{Map, Value, json};
use sloppod_contracts::forge::{RepoName, is_hosted};
use sloppod_contracts::{BOT_ACCOUNT, PERSONAL_ACCOUNT, find_repo, same_repo};
use sloppod_forgejo::Forgejo;

use super::{CredentialRow, Credentials, FORGEJO, Invalid, listed_names};

/// The host of the Forgejo a user names by its address or its host, as it's stored: lowercase, and one a repository's
/// name can start with ([`RepoName`]), so not GitHub's, an address, or one with a port.
fn host_named(given: &str) -> Result<String, String> {
    let (scheme, rest) = match given.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => ("https".to_owned(), given),
    };
    if scheme != "https" {
        return Err(
            "a Forgejo is reached over https, e.g. https://git.example.com: a token sent over anything else could be read on the way".into(),
        );
    }
    let host = rest.strip_suffix('/').unwrap_or(rest).to_ascii_lowercase();
    let example = format!("{host}/o/r");
    match RepoName::parse(&example) {
        Some(RepoName {
            host: Some(parsed), ..
        }) if parsed == host => Ok(host),
        _ => Err(format!(
            "{given:?} isn't a Forgejo's address: give its host alone, e.g. https://git.example.com, without a \
             username, port or path, and not GitHub's"
        )),
    }
}

/// The repositories a user says a token reaches, as whole names on `host`: each `owner/name`, or a whole name there.
fn repositories_named(config: &Map<String, Value>, host: &str) -> Result<Vec<String>, String> {
    let mut repos: Vec<String> = Vec::new();
    for given in listed_names(config, "repositories") {
        let hosted = match RepoName::parse(&given) {
            Some(RepoName {
                host: Some(of),
                path,
            }) => {
                if !of.eq_ignore_ascii_case(host) {
                    return Err(format!(
                        "{given} is on {of}, not {host}, which the token is for"
                    ));
                }
                format!("{host}/{path}")
            }
            _ => format!("{host}/{given}"),
        };
        if !is_hosted(&hosted) {
            return Err(format!("{given:?} isn't a repository's owner/name"));
        }
        if find_repo(&repos, &hosted).is_none() {
            repos.push(hosted);
        }
    }
    Ok(repos)
}

/// The repository on the token's own Forgejo that it reaches and is `wanted`, as the Forgejo names it: one of `listed`
/// (its `repositories` or `writable`), or, when it reaches more than were listed and `wanted` isn't among those that
/// were, any on that host, which the Forgejo then decides on when it's used.
fn reaches_as_listed(row: &CredentialRow, wanted: &str, listed: &str) -> Option<String> {
    let of = row.config("host")?;
    let RepoName {
        host: Some(host),
        path,
    } = RepoName::parse(wanted)?
    else {
        return None;
    };
    if !host.eq_ignore_ascii_case(of) {
        return None;
    }
    let named = |key: &str| {
        row.config[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .find(|repo| same_repo(repo, wanted))
            .map(str::to_owned)
    };
    named(listed).or_else(|| {
        let more = row.config["more_repositories"].as_bool() == Some(true);
        (more && named("repositories").is_none()).then(|| format!("{of}/{path}"))
    })
}

/// The repository a `forgejo` token reaches that's `wanted`.
pub(super) fn reaches(row: &CredentialRow, wanted: &str) -> Option<String> {
    reaches_as_listed(row, wanted, "repositories")
}

/// Whether reading a token's reach again could find it reaching `wanted`: only one on its own Forgejo, and where the
/// user named its repositories, one of those.
pub(super) fn could_reach(row: &CredentialRow, wanted: &str) -> bool {
    let its_own = RepoName::parse(wanted)
        .and_then(|repo| repo.host)
        .zip(row.config("host"))
        .is_some_and(|(host, of)| host.eq_ignore_ascii_case(of));
    its_own && (row.config["listed"].as_bool() != Some(true) || reaches(row, wanted).is_some())
}

/// The repository a bot's `forgejo` token can push to that's `wanted`: what a session uses unless told otherwise
/// (ADR 40). Never one through a person's token, which is always asked for (ADR 29).
pub fn bot_pushes(row: &CredentialRow, wanted: &str) -> Option<String> {
    if !is_bots(row) {
        return None;
    }
    reaches_as_listed(row, wanted, "writable")
}

/// Whether a credential is a `forgejo` token of a bot's account.
fn is_bots(row: &CredentialRow) -> bool {
    row.kind == FORGEJO && row.config("account") == Some(BOT_ACCOUNT)
}

impl CredentialRow {
    /// Whether it's a token that has a session act as a person (ADR 29): a GitHub token always, a Forgejo's unless the
    /// user said it's a bot's.
    pub fn is_persons(&self) -> bool {
        self.is_repository_token() && !is_bots(self)
    }

    /// What it is, for messages: `GitHub token` or `Forgejo token`.
    pub fn token_words(&self) -> &'static str {
        if self.kind == FORGEJO {
            "Forgejo token"
        } else {
            "GitHub token"
        }
    }

    /// The fields of a repository grant that has a session act with this token (ADR 29, ADR 40): its id, whose it is,
    /// and for a Forgejo's, whether that's a bot or a person. Every grant naming a token gets them here.
    pub fn acting_params(&self) -> Value {
        let mut params = json!({
            "credential": self.id.to_string(),
            "as": self.config("login").unwrap_or_default(),
        });
        if self.kind == FORGEJO {
            params["account"] = json!(if is_bots(self) {
                BOT_ACCOUNT
            } else {
                PERSONAL_ACCOUNT
            });
        }
        params
    }
}

impl Credentials {
    /// Where a Forgejo's requests go.
    pub(super) fn forgejo_base(&self, host: &str) -> String {
        self.forgejo_base
            .clone()
            .unwrap_or_else(|| format!("https://{host}"))
    }

    /// The config of a `forgejo` credential as stored: from what the user gives (`url` or `host`, `account`, and
    /// optionally `login` and `repositories`), or from a stored one, whose `listed` says whether they gave those.
    pub(super) async fn inspect_forgejo(
        &self,
        config: &Map<String, Value>,
        token: &str,
    ) -> anyhow::Result<Result<Value, Invalid>> {
        let text = |key: &str| {
            config
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
        };
        let host = match (text("url").map(host_named), text("host").map(host_named)) {
            (None, None) => {
                return Ok(Err(Invalid(
                    "a Forgejo needs its address, e.g. https://git.example.com".into(),
                )));
            }
            (Some(Err(why)), _) | (_, Some(Err(why))) => return Ok(Err(Invalid(why))),
            (Some(Ok(url)), Some(Ok(host))) if url != host => {
                return Ok(Err(Invalid(format!(
                    "`url` names {url} and `host` {host}; give one of them"
                ))));
            }
            (Some(Ok(host)), _) | (None, Some(Ok(host))) => host,
        };
        let account = match text("account") {
            Some(account @ (BOT_ACCOUNT | PERSONAL_ACCOUNT)) => account,
            _ => {
                return Ok(Err(Invalid(format!(
                    "say whose account the token is of: `account` is \"{BOT_ACCOUNT}\" (one made for sloppod, which \
                     sessions may use unless told otherwise) or \"{PERSONAL_ACCOUNT}\" (your own, which a session acts \
                     with only where you say so)"
                ))));
            }
        };
        if token.chars().any(|c| !c.is_ascii_graphic()) {
            return Ok(Err(Invalid(
                "an access token has no spaces or other such characters in it; paste the token alone".into(),
            )));
        }
        // Read from the Forgejo when the token was added, not said by the user: read again.
        let derived = config.get("listed").and_then(Value::as_bool) == Some(false);
        let (login, repositories) = if derived {
            (None, Vec::new())
        } else {
            match repositories_named(config, &host) {
                Ok(repositories) => (text("login"), repositories),
                Err(why) => return Ok(Err(Invalid(why))),
            }
        };
        if login.is_none() && !repositories.is_empty() {
            return Ok(Err(Invalid(
                "say whose token it is too (`login`): one made for specific repositories can't be asked".into(),
            )));
        }
        let found = Forgejo::inspect(
            &self.forgejo_base(&host),
            &host,
            token,
            login,
            &repositories,
        )
        .await
        .with_context(|| format!("asking {host} about the token"))?;
        Ok(match found {
            Ok(found) => Ok(json!({
                "host": host,
                "account": account,
                "login": found.login,
                "user_id": found.user_id,
                "version": found.version,
                "repositories": found.repositories,
                "writable": found.writable,
                "more_repositories": found.more_repositories,
                "listed": !repositories.is_empty(),
                "checked_at": Utc::now().to_rfc3339(),
            })),
            Err(why) => Err(Invalid(why)),
        })
    }

    /// Every repository the owner's bots can push to on a Forgejo, as last read: what new sessions are offered beside
    /// the GitHub App's.
    pub async fn bot_repos(&self, owner: &str) -> sqlx::Result<Vec<String>> {
        let mut repos: Vec<String> = Vec::new();
        for token in self.repository_tokens(owner).await? {
            for repo in token.config["writable"].as_array().into_iter().flatten() {
                if let Some(repo) = repo.as_str().and_then(|repo| bot_pushes(&token, repo))
                    && find_repo(&repos, &repo).is_none()
                {
                    repos.push(repo);
                }
            }
        }
        Ok(repos)
    }

    /// The first of the owner's bots' tokens that can push to `wanted` on a Forgejo, with the repository as it's named
    /// there: what a session acts on it with when nobody named a credential, as it does with the GitHub App on GitHub.
    /// Tokens that can't, as last read, are read again first ([`Credentials::reaching`]).
    pub async fn bot_pushing(
        &self,
        owner: &str,
        wanted: &str,
    ) -> sqlx::Result<Option<(CredentialRow, String)>> {
        let mut tokens = self.repository_tokens(owner).await?;
        tokens.retain(is_bots);
        for token in &tokens {
            if let Some(repo) = bot_pushes(token, wanted) {
                return Ok(Some((token.clone(), repo)));
            }
        }
        for token in tokens {
            if let (token, Some(repo)) = self.reaching_by(token, wanted, bot_pushes).await {
                return Ok(Some((token, repo)));
            }
        }
        Ok(None)
    }
}

#[cfg(any(test, feature = "test-util"))]
impl Credentials {
    /// Sends every Forgejo's requests to `base` in place of `https://<host>`: a fake one.
    pub fn with_forgejo_base(mut self, base: String) -> Self {
        self.forgejo_base = Some(base);
        self
    }

    /// Stores `client` as one of the owner's `forgejo` tokens, with `config` (its `host` and `login` are the client's),
    /// without asking the Forgejo, and returns its id.
    pub async fn add_forgejo_client(
        &self,
        owner: &str,
        mut config: Value,
        client: Forgejo,
    ) -> uuid::Uuid {
        config["host"] = json!(client.host());
        config["login"] = json!(client.login());
        let id = self.add_row(owner, FORGEJO, config).await;
        self.forgejo
            .lock()
            .await
            .insert(id, (Vec::new(), std::sync::Arc::new(client)));
        id
    }
}
