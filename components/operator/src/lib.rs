mod at_protocol_user_client;

use wstd::runtime::block_on;

use crate::{
    at_protocol_user_client::AtProtocolUserClient,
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
        let username =
            host::config_var("username").ok_or("No AT Protocol username provided".to_string())?;

        match action.data {
            TriggerData::Cron(TriggerDataCron { trigger_time: _ }) => {
                let client = AtProtocolUserClient::new(username);

                block_on(async move {
                    generate_payload(
                        client,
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
    did_bucket: Bucket,
    posts_bucket: Bucket,
) -> anyhow::Result<Vec<WasmResponse>> {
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

    let posts = client.fetch_posts(&did).await?;

    let responses = vec![];
    for post in posts {
        if !posts_bucket.exists(&post.uri)? {
            posts_bucket.set(&post.uri, &[])?;
            host::log(
                LogLevel::Info,
                &format!("New post {}: {}", post.uri, post.record.text),
            );

            // TODO: generate payload and response data
        }
    }

    Ok(responses)
}

export!(Component);
