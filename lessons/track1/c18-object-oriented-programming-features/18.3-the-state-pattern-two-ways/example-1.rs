trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        ""
    }
    fn name(&self) -> &'static str;
}

struct Draft;
struct PendingReview;
struct Published;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { Box::new(PendingReview) }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn name(&self) -> &'static str { "draft" }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { Box::new(Published) }
    fn name(&self) -> &'static str { "pending review" }
}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn content<'a>(&self, post: &'a Post) -> &'a str { &post.text }
    fn name(&self) -> &'static str { "published" }
}

pub struct Post {
    state: Option<Box<dyn State>>,
    text: String,
}

impl Post {
    pub fn new() -> Post {
        Post { state: Some(Box::new(Draft)), text: String::new() }
    }
    pub fn add_text(&mut self, t: &str) { self.text.push_str(t); }
    pub fn content(&self) -> &str { self.state.as_ref().unwrap().content(self) }
    pub fn request_review(&mut self) { if let Some(s) = self.state.take() { self.state = Some(s.request_review()); } }
    pub fn approve(&mut self) { if let Some(s) = self.state.take() { self.state = Some(s.approve()); } }
    fn status(&self) -> &'static str { self.state.as_ref().unwrap().name() }
}

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");
    println!("{:15} content: {:?}", post.status(), post.content());
    post.approve();                                  // ignored: drafts can't be approved
    println!("{:15} content: {:?}", post.status(), post.content());
    post.request_review();
    println!("{:15} content: {:?}", post.status(), post.content());
    post.approve();
    println!("{:15} content: {:?}", post.status(), post.content());
}