struct Tokenizer<'src, 'cfg> {
    text: &'src str,
    separators: &'cfg [char],
    pos: usize,
}

impl<'src, 'cfg> Tokenizer<'src, 'cfg> {
    fn next_token(&mut self) -> Option<&'src str> {          // tied to the text, not to self or the config
        let rest = &self.text[self.pos..];
        let rest_trimmed = rest.trim_start_matches(self.separators);
        if rest_trimmed.is_empty() {
            return None;
        }
        let start = self.pos + (rest.len() - rest_trimmed.len());
        let len = rest_trimmed.find(self.separators).unwrap_or(rest_trimmed.len());
        self.pos = start + len;
        Some(&self.text[start..start + len])
    }
}

fn first_tokens(text: &str) -> Vec<&str> {
    let seps = vec![' ', ',', ';'];                           // a short-lived configuration
    let mut t = Tokenizer { text, separators: &seps, pos: 0 };
    let mut out = Vec::new();
    while let Some(tok) = t.next_token() {
        out.push(tok);
    }
    out                                                       // tokens outlive `seps` and `t`
}

fn keep_forever<T: std::fmt::Debug + Send + 'static>(value: T) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || format!("background thread owns {value:?}"))
}

fn main() {
    let text = String::from("tea, cake; scones  jam");
    println!("{:?}", first_tokens(&text));
    println!("{}", keep_forever(String::from("an owned String is 'static")).join().unwrap());
    println!("{}", keep_forever(vec![1, 2, 3]).join().unwrap());
    let literal: &'static str = "lives for the whole program";
    println!("{}", keep_forever(literal).join().unwrap());
}