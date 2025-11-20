use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ResolveHandleResponse {
    pub did: String,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<ReplyRef>,
}

#[derive(Debug, Deserialize)]
pub struct ReplyRef {
    /// immediate post being replied to
    pub parent: PostRef,
    /// original post in the thread
    pub root: PostRef,
}

#[derive(Debug, Deserialize)]
pub struct PostRef {
    /// at://did:plc:xxx/app.bsky.feed.post/yyy
    pub uri: String,
    /// content identifier
    pub cid: String,
}
