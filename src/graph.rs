use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

pub struct Graph<'a> {
    names: Vec<&'a [u8]>,
    successors: Vec<Vec<usize>>,
}

impl<'a> Graph<'a> {
    pub fn parse(input: &'a [u8]) -> Result<Self, &'static str> {
        if input.contains(&0) {
            return Err("input contains a NUL byte");
        }

        let mut graph = Self {
            names: Vec::new(),
            successors: Vec::new(),
        };
        let mut ids = HashMap::new();
        let mut edges = HashSet::new();
        let mut tokens = input
            .split(|byte| matches!(byte, b' ' | b'\t' | b'\n'))
            .filter(|token| !token.is_empty());

        while let Some(from) = tokens.next() {
            let to = tokens
                .next()
                .ok_or("input contains an odd number of vertex names")?;
            let [from, to] = [from, to].map(|name| {
                *ids.entry(name).or_insert_with(|| {
                    let id = graph.names.len();
                    graph.names.push(name);
                    graph.successors.push(Vec::new());
                    id
                })
            });

            if from != to && edges.insert((from, to)) {
                graph.successors[from].push(to);
            }
        }

        Ok(graph)
    }

    pub fn write_paths(&self, output: &mut impl Write) -> io::Result<bool> {
        let vertex_count = self.names.len();
        if vertex_count == 0 {
            self.write_path(output, &[])?;
            return Ok(true);
        }

        let mut found = false;
        let mut visited = vec![false; vertex_count];
        let mut path = Vec::with_capacity(vertex_count);
        // Each iterator belongs to the vertex at the same path index.
        let mut next_edges = Vec::with_capacity(vertex_count);

        for start in 0..vertex_count {
            visited[start] = true;
            path.push(start);
            next_edges.push(self.successors[start].iter());

            while let Some(&vertex) = path.last() {
                if path.len() == vertex_count {
                    self.write_path(output, &path)?;
                    found = true;
                } else {
                    let edges = next_edges.last_mut().expect("each vertex has a cursor");
                    if let Some(&next) = edges.find(|&&next| !visited[next]) {
                        visited[next] = true;
                        path.push(next);
                        next_edges.push(self.successors[next].iter());
                        continue;
                    }
                }

                visited[vertex] = false;
                path.pop();
                next_edges.pop();
            }
        }

        Ok(found)
    }

    fn write_path(&self, output: &mut impl Write, path: &[usize]) -> io::Result<()> {
        for (index, &vertex) in path.iter().enumerate() {
            if index != 0 {
                output.write_all(b" ")?;
            }
            output.write_all(self.names[vertex])?;
        }
        output.write_all(b"\n")?;
        output.flush()
    }
}
