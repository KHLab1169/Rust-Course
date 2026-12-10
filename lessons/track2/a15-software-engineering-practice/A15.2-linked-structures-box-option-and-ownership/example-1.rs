struct Node {
    value: u32,
    next: Option<Box<Node>>,
}

fn push(head: &mut Option<Box<Node>>, value: u32) {
    let next = head.take(); // move the old list out, leaving None
    *head = Some(Box::new(Node { value, next }));
}

fn pop(head: &mut Option<Box<Node>>) -> Option<u32> {
    let node = head.take()?;
    *head = node.next;
    Some(node.value)
}

fn dequeue(inbox: &mut Option<Box<Node>>, outbox: &mut Option<Box<Node>>) -> Option<u32> {
    if outbox.is_none() {
        while let Some(v) = pop(inbox) {
            push(outbox, v); // reversing restores arrival order
        }
    }
    pop(outbox)
}

fn main() {
    let (mut inbox, mut outbox) = (None, None);
    for job in [1, 2, 3] {
        push(&mut inbox, job);
    }
    let first = dequeue(&mut inbox, &mut outbox);
    push(&mut inbox, 4);
    let mut rest = Vec::new();
    while let Some(v) = dequeue(&mut inbox, &mut outbox) {
        rest.push(v);
    }
    println!("first served: {first:?}, then: {rest:?}");
}