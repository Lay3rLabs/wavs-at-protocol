mod at_protocol;

use wstd::runtime::block_on;

use crate::{
    at_protocol::AtProtocolUserClient,
    host::LogLevel,
    wasi::keyvalue::store::{self, Bucket},
    wavs::{operator::input::TriggerData, types::events::TriggerDataCron},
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

struct Component;

impl Guest for Component {
    fn run(action: TriggerAction) -> std::result::Result<Vec<WasmResponse>, String> {
        let username = std::env::var("WAVS_ENV_OPERATOR_USERNAME")
            .map_err(|_| "No AT Protocol username provided (set WAVS_ENV_OPERATOR_USERNAME)".to_string())?;

        let target_handle = std::env::var("WAVS_ENV_OPERATOR_TARGET_HANDLE")
            .map_err(|_| "No target_handle provided (set WAVS_ENV_OPERATOR_TARGET_HANDLE)".to_string())?;

        match action.data {
            TriggerData::Cron(TriggerDataCron { trigger_time: _ }) => {
                let client = AtProtocolUserClient::new(username);

                block_on(async move {
                    generate_payload(
                        client,
                        target_handle,
                        store::open(DID_KEY).map_err(|e| e.to_string())?,
                        store::open(POSTS_KEY).map_err(|e| e.to_string())?,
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
    client: AtProtocolUserClient,
    target_handle: String,
    did_bucket: Bucket,
    posts_bucket: Bucket,
) -> anyhow::Result<Vec<WasmResponse>> {
    // resolve the monitoring username to DID
    let did = if let Some(cached_did) = did_bucket.get(client.username())? {
        String::from_utf8(cached_did)?
    } else {
        let did = client.fetch_did().await?;
        did_bucket.set(client.username(), did.as_bytes())?;
        did
    };
    host::log(
        LogLevel::Info,
        &format!("Resolved username {} to DID {did}", client.username()),
    );

    // resolve the target handle (@wavs) to DID
    let target_did = if let Some(cached_target_did) = did_bucket.get(&target_handle)? {
        String::from_utf8(cached_target_did)?
    } else {
        let target_client = AtProtocolUserClient::new(target_handle.clone());
        let target_did = target_client.fetch_did().await?;
        did_bucket.set(&target_handle, target_did.as_bytes())?;
        target_did
    };
    host::log(
        LogLevel::Info,
        &format!(
            "Resolved target handle {} to DID {target_did}",
            target_handle
        ),
    );

    let posts = client.fetch_posts(&did).await?;

    let responses = vec![];
    for post in posts {
        // if this a reply (we don't want all the posts)
        if let Some(reply_ref) = &post.record.reply {
            // extract the DID from the parent URI (at://did:plc:xxx/app.bsky.feed.post/yyy)
            if let Some(parent_did) = reply_ref.parent.uri.split('/').nth(2) {
                // is this post a reply to the target account (@wavs)
                if parent_did == target_did {
                    if !posts_bucket.exists(&post.uri)? {
                        posts_bucket.set(&post.uri, &[])?;

                        // extract post id from uri (only last segment)
                        let post_id = post.uri.split('/').last().unwrap_or(&post.uri);

                        host::log(
                            LogLevel::Info,
                            &format!(
                                "New reply from {} - Post ID: {} - Content: {}",
                                post.author.handle, post_id, post.record.text
                            ),
                        );

                        // TODO: generate payload and response data
                    }
                }
            }
        }
    }

    Ok(responses)
}

export!(Component);
