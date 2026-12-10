struct Graph {
    names: Vec<&'static str>,
    edges: Vec<Vec<usize>>, // edges[i] = indices of the nodes i points to
}

impl Graph {
    fn add(&mut self, name: &'static str) -> usize {
        self.names.push(name);
        self.edges.push(Vec::new());
        self.names.len() - 1
    }

    fn reachable(&self, start: usize) -> Vec<&'static str> {
        let mut seen = vec![false; self.names.len()];
        let mut stack = vec![start];
        let mut order = Vec::new();
        while let Some(n) = stack.pop() {
            if std::mem::replace(&mut seen[n], true) {
                continue;
            }
            order.push(self.names[n]);
            stack.extend(self.edges[n].iter().rev());
        }
        order
    }
}

fn main() {
    let mut g = Graph { names: Vec::new(), edges: Vec::new() };
    let (api, db, cache, queue, mail) = (g.add("api"), g.add("db"), g.add("cache"), g.add("queue"), g.add("mail"));
    g.edges[api].extend([cache, db, queue]);
    g.edges[cache].push(db);
    g.edges[queue].push(mail);
    g.edges[mail].push(api); // a cycle, which single ownership could not express
    println!("api depends on: {:?}", g.reachable(api));
    println!("cache depends on: {:?}", g.reachable(cache));
}