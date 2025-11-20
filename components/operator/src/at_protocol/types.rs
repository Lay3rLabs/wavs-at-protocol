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
}
