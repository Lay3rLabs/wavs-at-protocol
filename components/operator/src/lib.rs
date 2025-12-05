mod at_protocol_client;
mod attestation;

use alloy_primitives::FixedBytes;
use atrium_api::{app::bsky::feed::post, types::TryFromUnknown};
use serde::{Deserialize, Serialize};
use wstd::runtime::block_on;

use crate::{
    at_protocol_client::AtProtocolClient,
    attestation::{build_attestation_payload, ReplyData},
    host::LogLevel,
    wasi::keyvalue::store::{self, Bucket},
    wavs::{
        operator::input::TriggerData,
        types::events::{TriggerDataAtprotoEvent, TriggerDataCron},
    },
};

wit_bindgen::generate!({
    path: "../../wit-definitions/operator/wit",
    world: "wavs-world",
    generate_all,
    with: {
        "wasi:io/poll@0.2.0": wasip2::io::poll
    },
    features: ["tls"]
});

const POSTS_KEY: &str = "posts";
const DID_KEY: &str = "did";
const REPLIES_KEY_PREFIX: &str = "replies";
const POST_TTL_NANOS: u64 = 1_209_600_000_000_000; // 2 weeks in nanos
const POST_LIMIT: u32 = 20;

#[derive(Serialize, Deserialize)]
struct PostConfig {
    pub expiration_nanos: u64,
}

impl PostConfig {
    pub fn new(expiration_nanos: u64) -> Self {
        PostConfig { expiration_nanos }
    }
}

struct Component;

impl Guest for Component {
    fn run(action: TriggerAction) -> std::result::Result<Vec<WasmResponse>, String> {
        let target_handle = std::env::var("WAVS_ENV_OPERATOR_TARGET_HANDLE").map_err(|_| {
            "No target_handle provided (set WAVS_ENV_OPERATOR_TARGET_HANDLE)".to_string()
        })?;

        match action.data {
            TriggerData::Cron(TriggerDataCron { trigger_time }) => {
                let client = AtProtocolClient::new();

                block_on(async move {
                    generate_payload(
                        client,
                        target_handle,
                        trigger_time.nanos,
                        store::open(DID_KEY).map_err(|e| e.to_string())?,
                        store::open(POSTS_KEY).map_err(|e| e.to_string())?,
                    )
                    .await
                    .map_err(|e| e.to_string())
                })
            }
            TriggerData::AtprotoEvent(TriggerDataAtprotoEvent {
                sequence: _,
                timestamp,
                repo,
                collection,
                rkey,
                action,
                cid: _,
                record_data,
            }) => {
                let client = AtProtocolClient::new();
                let timestamp: u64 = timestamp
                    .try_into()
                    .map_err(|_| "Invalid timestamp for atproto event".to_string())?;

                block_on(async move {
                    handle_atproto_event(
                        client,
                        target_handle,
                        timestamp,
                        repo,
                        collection,
                        rkey,
                        action,
                        record_data,
                    )
                    .await
                    .map_err(|e| e.to_string())
                })
            }
            _ => unimplemented!("Trigger data variant not implemented"),
        }
    }
}

pub async fn generate_payload(
    client: AtProtocolClient,
    target_handle: String,
    timestamp: u64,
    did_bucket: Bucket,
    posts_bucket: Bucket,
) -> anyhow::Result<Vec<WasmResponse>> {
    // resolve the monitoring username to DID
    let did = if let Some(cached_did) = did_bucket.get(&target_handle)? {
        String::from_utf8(cached_did)?
    } else {
        let did = client.fetch_did(&target_handle).await?;
        did_bucket.set(&target_handle, did.as_bytes())?;
        did
    };
    host::log(
        LogLevel::Info,
        &format!("Resolved target handle {} to DID {did}", &target_handle),
    );

    let posts = client.fetch_posts(&did, POST_LIMIT).await?;

    let mut responses = vec![];
    let schema_uid = get_schema_uid()?;
    for feed_post in posts {
        let post_view = feed_post.data.post.data;
        let post_uri = post_view.uri;

        // Set attestation expiration limits
        if !posts_bucket.exists(&post_uri)? {
            let expiration = timestamp.saturating_add(POST_TTL_NANOS);
            posts_bucket.set(
                &post_uri,
                &serde_json::to_vec(&PostConfig::new(expiration))?,
            )?;
        }
    }

    let posts = posts_bucket.list_keys(None)?;

    for post_uri in posts.keys {
        // Create a replies bucket for this post
        let replies_key = &format!("{REPLIES_KEY_PREFIX}_{post_uri}");
        let replies_bucket = store::open(replies_key)?;

        // Get the post's thread
        let replies_result = client.get_post_thread(&post_uri).await;

        if let Ok(replies) = replies_result {
            for reply in replies {
                // If we have not seen this reply, then attest
                if !replies_bucket.exists(&reply.uri)? {
                    replies_bucket.set(&reply.uri, &[])?;

                    let record: post::Record =
                        TryFromUnknown::try_from_unknown(reply.record.clone())?;

                    host::log(
                        LogLevel::Info,
                        &format!(
                            "Post ID: {} - New reply from {} - Content: {}",
                            post_uri,
                            reply.author.did.as_str(),
                            record.text
                        ),
                    );

                    let reply_data = ReplyData {
                        author_did: reply.author.did.as_str().to_string(),
                        reply_text: record.text.clone(),
                        reply_uri: reply.uri.clone(),
                        parent_post_uri: post_uri.clone(),
                        timestamp,
                    };

                    match build_attestation_payload(reply_data, schema_uid) {
                        Ok(response) => responses.push(response),
                        Err(e) => host::log(
                            LogLevel::Error,
                            &format!("Failed to build attestation: {}", e),
                        ),
                    }
                }
            }
        } else {
            host::log(
                LogLevel::Error,
                &format!(
                    "Error getting replies from post {post_uri}: {}",
                    replies_result.unwrap_err()
                ),
            )
        }

        // Cleanup
        let post_config: PostConfig = serde_json::from_slice(
            &posts_bucket
                .get(&post_uri)?
                .expect("Post expected from list"),
        )?;
        if post_config.expiration_nanos < timestamp {
            posts_bucket.delete(&post_uri)?;
            replies_bucket.delete(replies_key)?;
        }
    }

    Ok(responses)
}

pub async fn handle_atproto_event(
    client: AtProtocolClient,
    target_handle: String,
    timestamp: u64,
    repo: String,
    collection: String,
    rkey: String,
    action: String,
    _record_data: Option<String>,
) -> anyhow::Result<Vec<WasmResponse>> {
    // Only process post creation events
    if collection != "app.bsky.feed.post" || action != "create" {
        host::log(
            LogLevel::Info,
            &format!(
                "Ignoring event: collection={}, action={}",
                collection, action
            ),
        );
        return Ok(vec![]);
    }

    // Construct the post URI from the event data (repo already includes full DID prefix)
    let post_uri = format!("at://{}/app.bsky.feed.post/{}", repo, rkey);

    host::log(
        LogLevel::Info,
        &format!("Processing post event for URI: {}", post_uri),
    );

    // Check if this post has a parent (is a reply)
    let parent_uri = match client.get_parent_post_uri(&post_uri).await {
        Ok(Some(parent)) => {
            host::log(
                LogLevel::Info,
                &format!("Post is a reply to parent: {}", parent),
            );
            parent
        }
        Ok(None) => {
            host::log(LogLevel::Info, "Post is not a reply, skipping");
            return Ok(vec![]);
        }
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Error checking parent post: {}", e),
            );
            return Ok(vec![]);
        }
    };

    // Get the parent post's author DID
    let _parent_post_record = match client.get_post_record(&parent_uri).await {
        Ok(record) => record,
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Error fetching parent post record: {}", e),
            );
            return Ok(vec![]);
        }
    };

    // Extract the parent author's DID from the parent post URI
    // The URI format is: at://did:plc:.../app.bsky.feed.post/...
    let parent_did = match extract_did_from_uri(&parent_uri) {
        Ok(did) => did,
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Error extracting DID from parent URI: {}", e),
            );
            return Ok(vec![]);
        }
    };

    // Get the handle for the parent post's author
    let parent_handle = match client.fetch_handle(&parent_did).await {
        Ok(handle) => {
            host::log(
                LogLevel::Info,
                &format!("Parent post author handle: {}", handle),
            );
            handle
        }
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Error fetching handle for parent author: {}", e),
            );
            return Ok(vec![]);
        }
    };

    // Check if the parent post is by the targeted handle
    if parent_handle != target_handle {
        host::log(
            LogLevel::Info,
            &format!(
                "Parent post author '{}' does not match target handle '{}', skipping",
                parent_handle, target_handle
            ),
        );
        return Ok(vec![]);
    }

    host::log(
        LogLevel::Info,
        &format!("Parent post is by targeted handle! Creating response for reply",),
    );

    // Get the current post's record for the reply text
    let current_post_record = match client.get_post_record(&post_uri).await {
        Ok(record) => record,
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Error fetching current post record: {}", e),
            );
            return Ok(vec![]);
        }
    };

    // Extract the author's DID from the current post URI
    let author_did = match extract_did_from_uri(&post_uri) {
        Ok(did) => did,
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Error extracting DID from post URI: {}", e),
            );
            return Ok(vec![]);
        }
    };

    // Create the reply data
    let reply_data = ReplyData {
        author_did,
        reply_text: current_post_record.text.clone(),
        reply_uri: post_uri.clone(),
        parent_post_uri: parent_uri.clone(),
        timestamp,
    };

    // Build and return the attestation
    let schema_uid = get_schema_uid()?;
    match build_attestation_payload(reply_data, schema_uid) {
        Ok(response) => {
            host::log(
                LogLevel::Info,
                &format!("Created attestation for reply to {}", target_handle),
            );
            Ok(vec![response])
        }
        Err(e) => {
            host::log(
                LogLevel::Error,
                &format!("Failed to build attestation: {}", e),
            );
            Ok(vec![])
        }
    }
}

/// Extract DID from an ATProto URI
/// URI format: at://did:.../collection/rkey
fn extract_did_from_uri(uri: &str) -> anyhow::Result<String> {
    let parts: Vec<&str> = uri.split('/').collect();
    if parts.len() >= 3 && parts[0] == "at:" {
        Ok(parts[2].to_string())
    } else {
        Err(anyhow::anyhow!("Invalid ATProto URI format: {}", uri))
    }
}

fn get_schema_uid() -> anyhow::Result<FixedBytes<32>> {
    let schema_str = std::env::var("WAVS_ENV_EAS_SCHEMA_UID")
        .map_err(|_| anyhow::anyhow!("WAVS_ENV_EAS_SCHEMA_UID not set"))?;

    schema_str
        .parse()
        .map_err(|e| anyhow::anyhow!("Invalid schema UID: {}", e))
}

export!(Component);
