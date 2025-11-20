use atrium_api::{
    app::bsky::feed::{defs::FeedViewPost, get_author_feed},
    com::atproto::identity::resolve_handle,
};
use wavs_wasi_utils::http::{fetch_json, http_request_get};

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
            "{}/{}?handle={}",
            self.api_base,
            resolve_handle::NSID,
            self.username
        );

        let request = http_request_get(&resolve_url)?;

        let response: resolve_handle::Output = fetch_json(request).await?;

        Ok(String::from(response.data.did))
    }

    /// Fetch posts for a given DID
    /// Returns a list of posts with their content, author info, and metadata
    pub async fn fetch_posts(&self, did: &str) -> anyhow::Result<Vec<FeedViewPost>> {
        let feed_url = format!(
            "{}/{}?actor={}&limit=100",
            self.api_base,
            get_author_feed::NSID,
            did
        );

        let request = http_request_get(&feed_url)?;
        let response: get_author_feed::Output = fetch_json(request).await?;

        Ok(response.data.feed)
    }
}
