use atrium_api::{
    app::bsky::feed::{
        defs::{FeedViewPost, PostViewData, ThreadViewPostRepliesItem},
        get_author_feed,
        get_post_thread::{self, OutputThreadRefs},
        get_posts, post,
    },
    com::atproto::identity::resolve_handle,
    com::atproto::repo::describe_repo,
    types::{Object, TryFromUnknown, Union},
};
use wavs_wasi_utils::http::{fetch_json, http_request_get};

use crate::host::{self, LogLevel};

pub struct AtProtocolClient {
    api_base: String,
}

impl Default for AtProtocolClient {
    fn default() -> Self {
        Self::new()
    }
}

impl AtProtocolClient {
    pub fn new() -> Self {
        Self {
            api_base: "https://public.api.bsky.app/xrpc".to_string(),
        }
    }

    /// Fetch the DID (Decentralized Identifier) for a given username
    /// This converts a username like "alice.bsky.social" to a DID like "did:plc:..."
    pub async fn fetch_did(&self, username: &str) -> anyhow::Result<String> {
        let resolve_url = format!(
            "{}/{}?handle={username}",
            self.api_base,
            resolve_handle::NSID,
        );

        let request = http_request_get(&resolve_url)?;

        let response: resolve_handle::Output = fetch_json(request).await?;

        Ok(String::from(response.data.did))
    }

    /// Fetch posts for a given DID
    /// Returns a list of posts with their content, author info, and metadata
    pub async fn fetch_posts(&self, did: &str, limit: u32) -> anyhow::Result<Vec<FeedViewPost>> {
        let feed_url = format!(
            "{}/{}?actor={}&limit={limit}",
            self.api_base,
            get_author_feed::NSID,
            did
        );

        let request = http_request_get(&feed_url)?;
        let response: get_author_feed::Output = fetch_json(request).await?;

        Ok(response.data.feed)
    }

    /// Fetch a post thread for a given post URI
    /// Returns the thread view with the post and its replies
    pub async fn get_post_thread(&self, uri: &str) -> anyhow::Result<Vec<Object<PostViewData>>> {
        let url = format!(
            "{}/{}?uri={uri}&depth=1",
            self.api_base,
            get_post_thread::NSID
        );

        let request = http_request_get(&url)?;
        let response: get_post_thread::Output = fetch_json(request).await?;

        let mut result = vec![];
        match &response.thread {
            Union::Refs(refs) => match refs {
                OutputThreadRefs::AppBskyFeedDefsThreadViewPost(post_thread) => {
                    // Process replies recursively if needed
                    if let Some(replies) = &post_thread.data.replies {
                        for reply_union in replies {
                            if let Union::Refs(refs) = reply_union {
                                match refs {
                                    ThreadViewPostRepliesItem::ThreadViewPost(thread) => {
                                        result.push(thread.post.clone());
                                    }
                                    _ => {
                                        host::log(
                                            LogLevel::Error,
                                            &format!("Could not get reply for post {uri}"),
                                        );
                                    }
                                };
                            }
                        }
                    }
                    Ok(result)
                }
                OutputThreadRefs::AppBskyFeedDefsNotFoundPost(_) => {
                    Err(anyhow::anyhow!("Post not found: {}", uri))
                }
                OutputThreadRefs::AppBskyFeedDefsBlockedPost(_) => {
                    Err(anyhow::anyhow!("Post is blocked: {}", uri))
                }
            },
            _ => Err(anyhow::anyhow!("Could not parse post thread: {}", uri)),
        }
    }

    /// Fetch a specific post record by URI
    pub async fn get_post_record(&self, uri: &str) -> anyhow::Result<post::Record> {
        let url = format!("{}/{}?uris={uri}", self.api_base, get_posts::NSID);

        let request = http_request_get(&url)?;
        let response: get_posts::Output = fetch_json(request).await?;

        if let Some(post_data) = response.data.posts.into_iter().next() {
            Ok(TryFromUnknown::try_from_unknown(post_data.data.record)?)
        } else {
            Err(anyhow::anyhow!("Post not found: {}", uri))
        }
    }

    /// Check if a post is a reply to another post
    /// Returns the parent URI if it exists, None otherwise
    pub async fn get_parent_post_uri(&self, uri: &str) -> anyhow::Result<Option<String>> {
        let post_record = self.get_post_record(uri).await?;
        Ok(post_record.reply.clone().map(|r| r.parent.uri.clone()))
    }

    /// Get the handle (username) for a given DID
    /// This converts a DID like "did:plc:..." to a username like "alice.bsky.social"
    /// Uses the com.atproto.repo.describeRepo endpoint to get repository information
    pub async fn fetch_handle(&self, did: &str) -> anyhow::Result<String> {
        let describe_url = format!("{}/{}?repo={}", self.api_base, describe_repo::NSID, did);

        let request = http_request_get(&describe_url)?;
        let response: describe_repo::Output = fetch_json(request).await?;

        Ok(response.data.handle.to_string())
    }
}
