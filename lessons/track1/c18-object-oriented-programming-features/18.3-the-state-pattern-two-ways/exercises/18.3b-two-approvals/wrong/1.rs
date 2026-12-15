pub struct Post { content: String }
pub struct DraftPost { content: String }
pub struct PendingReviewPost { content: String }
pub struct HalfApprovedPost { content: String }

impl Post {
    #[allow(clippy::new_ret_no_self)] // the lesson's design: a new post starts as a DraftPost
    pub fn new() -> DraftPost { DraftPost { content: String::new() } }
    pub fn content(&self) -> &str { &self.content }
}
impl DraftPost {
    pub fn add_text(&mut self, t: &str) { self.content.push_str(t); }
    pub fn request_review(self) -> PendingReviewPost { PendingReviewPost { content: self.content } }
}
impl PendingReviewPost {
    pub fn approve(self) -> HalfApprovedPost { HalfApprovedPost { content: self.content } }
    pub fn reject(self) -> DraftPost { DraftPost { content: self.content } }
}
impl HalfApprovedPost {
    pub fn approve(self) -> Post { Post { content: String::new() } }
    pub fn reject(self) -> DraftPost { DraftPost { content: self.content } }
}

fn main() {
    let mut d = Post::new();
    d.add_text("Two reviewers agree");
    let published = d.request_review().approve().approve();
    println!("{}", published.content());
    // d.request_review().approve().content(); // error: no method `content` on HalfApprovedPost
}
