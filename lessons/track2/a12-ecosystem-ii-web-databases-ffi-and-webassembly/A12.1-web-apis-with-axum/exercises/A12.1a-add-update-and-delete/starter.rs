/// In your project, also derive Serialize, so axum can send it as JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: u32,
    pub text: String,
}

pub fn update(notes: &mut [Note], id: u32, text: String) -> Option<Note> {
    todo!()
}

pub fn remove(notes: &mut Vec<Note>, id: u32) -> bool {
    todo!()
}

fn main() {
    let mut notes = vec![Note { id: 1, text: "first".into() }];
    println!("{:?}", update(&mut notes, 1, "changed".into()));
    println!("{} {}", remove(&mut notes, 1), remove(&mut notes, 1));
}
