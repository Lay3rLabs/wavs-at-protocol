use serde::Deserialize;
use wavs_wasi_utils::http::{fetch_json, http_request_get};

#[derive(Debug, Deserialize)]
struct ResolveHandleResponse {
    did: String,
}

#[derive(Debug, Deserialize)]
pub struct AuthorFeedResponse {
    pub feed: Vec<Post>,
}

#[derive(Debug, Deserialize)]
pub struct Post {
    pub uri: String,
    pub author: Author,
    pub record: PostRecord,
}

#[derive(Debug, Deserialize)]
pub struct Author {
    pub did: String,
    pub handle: String,
}

#[derive(Debug, Deserialize)]
pub struct PostRecord {
    pub text: String,
    pub created_at: String,
}

pub struct AtProtocolUserClient {
    // Username we are reading from
    username: String,
    api_base: String,
}

impl AtProtocolUserClient {
    pub fn new(username: String) -> Self {
        Self {
            username,
            api_base: "https://public.api.bsky.app/xrpc".to_string(),
        }
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    /// Fetch the DID (Decentralized Identifier) for a given username
    /// This converts a username like "alice.bsky.social" to a DID like "did:plc:..."
    pub async fn fetch_did(&self) -> anyhow::Result<String> {
        let resolve_url = format!(
            "{}/com.atproto.identity.resolveHandle?handle={}",
            self.api_base, self.username
        );

        let request = http_request_get(&resolve_url)?;

        let response: ResolveHandleResponse = fetch_json(request).await?;

        Ok(response.did)
    }

    /// Fetch posts for a given DID
    /// Returns a list of posts with their content, author info, and metadata
    pub async fn fetch_posts(&self, did: &str) -> anyhow::Result<Vec<Post>> {
        let feed_url = format!(
            "{}/app.bsky.feed.getAuthorFeed?actor={}&limit=100",
            self.api_base, did
        );

        let request = http_request_get(&feed_url)?;
        let response: AuthorFeedResponse = fetch_json(request).await?;

        Ok(response.feed)
    }
}
