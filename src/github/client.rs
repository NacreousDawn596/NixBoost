// NixBoost - GitHub search and flake helpers
// Copyright (C) 2025 nacreousdawn596, compiledkernel-idk and NixBoost contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! Search public GitHub repositories and convert repository locations to Nix flake refs.

use anyhow::{anyhow, bail, Result};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

const GITHUB_SEARCH_URL: &str = "https://api.github.com/search/repositories";

#[derive(Debug, Deserialize)]
struct SearchResponse {
    #[serde(default)]
    items: Vec<GitHubRepository>,
}

/// A repository returned by GitHub's repository search API.
#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRepository {
    pub full_name: String,
    pub html_url: String,
    pub description: Option<String>,
    pub stargazers_count: u64,
    pub forks_count: u64,
    pub language: Option<String>,
    pub default_branch: String,
    pub updated_at: String,
}

/// Lightweight GitHub API client. GITHUB_TOKEN (or GH_TOKEN) is optional,
/// but improves rate limits for repeated searches.
pub struct GitHubClient {
    client: Client,
    token: Option<String>,
}

impl GitHubClient {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(8))
            .user_agent(format!("nixboost/{}", env!("CARGO_PKG_VERSION")))
            .build()?;

        let token = std::env::var("GITHUB_TOKEN")
            .or_else(|_| std::env::var("GH_TOKEN"))
            .ok()
            .filter(|value| !value.trim().is_empty());

        Ok(Self { client, token })
    }

    /// Search public repositories using the user's query verbatim. This deliberately
    /// avoids appending a mandatory "nix" term: searching for an arbitrary project
    /// (for example "twinfi") should not hide repositories without "nix" in metadata.
    pub async fn search_repositories(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<GitHubRepository>> {
        let query = query.trim();
        if query.is_empty() {
            bail!("GitHub search query cannot be empty");
        }

        let bounded_limit = limit.clamp(1, 100);
        let search_query = query.to_string();
        let per_page = bounded_limit.to_string();
        let mut request = self
            .client
            .get(GITHUB_SEARCH_URL)
            .header("Accept", "application/vnd.github+json")
            .query(&[
                ("q", search_query.as_str()),
                ("sort", "stars"),
                ("order", "desc"),
                ("per_page", per_page.as_str()),
            ]);

        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }

        let response = request.send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let hint = if status.as_u16() == 403 || status.as_u16() == 429 {
                " Set GITHUB_TOKEN to increase the API rate limit."
            } else {
                ""
            };
            return Err(anyhow!(
                "GitHub repository search failed ({}): {}{}",
                status,
                body.trim(),
                hint
            ));
        }

        let payload: SearchResponse = response.json().await?;
        Ok(payload.items)
    }

    /// Convert common GitHub repository spellings into Nix flake references.
    ///
    /// Accepted forms: OWNER/REPO, a GitHub repository URL, github:OWNER/REPO,
    /// or an explicit Nix flake URL such as git+https://... and path:....
    pub fn flake_ref(target: &str, attribute: Option<&str>) -> Result<String> {
        let target = target.trim();
        if target.is_empty() {
            bail!("GitHub repository or flake reference cannot be empty");
        }

        if let Some(attribute) = attribute {
            let attribute = attribute.trim();
            if attribute.is_empty()
                || attribute.contains('#')
                || attribute.chars().any(char::is_whitespace)
            {
                bail!("Invalid flake attribute: {}", attribute);
            }
            if target.contains('#') {
                bail!("The reference already contains an attribute; omit --attribute");
            }
        }

        let canonical = if let Some(rest) = target.strip_prefix("https://github.com/") {
            let repo = rest.trim_end_matches('/').trim_end_matches(".git");
            let parts: Vec<&str> = repo.split('/').collect();
            if parts.len() != 2 || parts.iter().any(|part| part.is_empty()) {
                bail!("Expected a GitHub repository URL in OWNER/REPO form");
            }
            format!("github:{}/{}", parts[0], parts[1])
        } else if target.starts_with("github:")
            || target.starts_with("git+")
            || target.starts_with("path:")
            || target.starts_with("flake:")
        {
            target.to_string()
        } else {
            let repo = target.trim_end_matches('/').trim_end_matches(".git");
            let parts: Vec<&str> = repo.split('/').collect();
            if parts.len() != 2 || parts.iter().any(|part| part.is_empty()) {
                bail!("Expected OWNER/REPO, a GitHub URL, or an explicit Nix flake reference");
            }
            if parts
                .iter()
                .any(|part| part.contains(':') || part.contains('#') || part.contains('?'))
            {
                bail!("Invalid GitHub repository name: {}", target);
            }
            format!("github:{}/{}", parts[0], parts[1])
        };

        match attribute {
            Some(attribute) => Ok(format!("{}#{}", canonical, attribute.trim())),
            None => Ok(canonical),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_repo_becomes_github_flake() {
        assert_eq!(
            GitHubClient::flake_ref("owner/repo", None).unwrap(),
            "github:owner/repo"
        );
    }

    #[test]
    fn github_url_and_attribute_are_normalized() {
        assert_eq!(
            GitHubClient::flake_ref(
                "https://github.com/owner/repo.git",
                Some("packages.x86_64-linux.default")
            )
            .unwrap(),
            "github:owner/repo#packages.x86_64-linux.default"
        );
    }

    #[test]
    fn explicit_attribute_is_not_duplicated() {
        assert!(GitHubClient::flake_ref("github:owner/repo#app", Some("app")).is_err());
    }

    #[test]
    fn invalid_repository_is_rejected() {
        assert!(GitHubClient::flake_ref("owner", None).is_err());
    }
}
