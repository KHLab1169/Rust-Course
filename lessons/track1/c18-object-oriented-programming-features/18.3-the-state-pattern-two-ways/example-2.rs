pub struct DraftPost { text: String }
pub struct PendingReviewPost { text: String }
pub struct Post { text: String }

impl DraftPost {
    pub fn new() -> DraftPost { DraftPost { text: String::new() } }
    pub fn add_text(&mut self, t: &str) { self.text.push_str(t); }
    pub fn request_review(self) -> PendingReviewPost { PendingReviewPost { text: self.text } }
}

impl PendingReviewPost {
    pub fn approve(self) -> Post { Post { text: self.text } }
}

impl Post {
    pub fn content(&self) -> &str { &self.text }
}

fn main() {
    let mut draft = DraftPost::new();
    draft.add_text("I ate a salad for lunch today");
    println!("{}", draft.content());                // drafts have no content() method
    let post = draft.request_review().approve();
    println!("{}", post.content());
}