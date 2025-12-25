pub trait Graph<'a, NODE> {
    fn nodes(&'a self) -> Vec<NODE>;
    fn connect(&'a mut self, i: NODE, j: NODE, n: u8);
    fn disconnect(&'a mut self, i: NODE, j: NODE) -> u8;
    fn connected_from(&'a self, k: NODE) -> Vec<(NODE, u8)>;
    fn connected_to(&'a self, k: NODE) -> Vec<(NODE, u8)>;
    fn merge(&'a mut self, a: NODE, b: NODE);
    fn reduce(&'a mut self, preserve: &[NODE]);
}

pub struct BaseGraph {
    size: usize,
    m: Vec<u8>,
}

impl BaseGraph {
    pub fn new(size: usize) -> Self {
        // create an empty connection matrix
        Self {
            size,
            m: vec![0; size * size],
        }
    }

    // show connection matrix
    pub fn show(&self) {
        eprintln!("--");
        for chunk in self.m.chunks(self.size) {
            let mut w = String::new();
            for q in chunk {
                w.push_str(&format!("{q:02}"));
            }
            eprintln!("{w}");
        }
    }

    // set value to matrix at given coordinates
    fn set(&mut self, x: usize, y: usize, q: u8) {
        self.m[x + y * self.size] = q;
    }

    // add value to matrix at given coordinates
    fn add(&mut self, x: usize, y: usize, dq: i8) {
        let q = &mut self.m[x + y * self.size];
        *q = q.checked_add_signed(dq).unwrap();
    }

    fn get(&self, x: usize, y: usize) -> u8 {
        self.m[x + y * self.size]
    }

    // return true if i is connected to j
    fn connected(&self, i: usize, j: usize) -> bool {
        self.get(i, j) != 0
    }
}

impl<'a> Graph<'a, usize> for BaseGraph {
    // iterate over nodes
    fn nodes(&self) -> Vec<usize> {
        (0..self.size).collect()
    }

    // connect n-times node i to node j
    fn connect(&mut self, i: usize, j: usize, n: u8) {
        assert!(i != j);
        self.add(i, j, n as i8);
    }

    // disconnect node i from node j, return number of connections
    fn disconnect(&mut self, i: usize, j: usize) -> u8 {
        assert!(i != j);
        let n = self.get(i, j);
        self.set(i, j, 0);
        n
    }

    // return nodes which are connected from k
    fn connected_from(&self, k: usize) -> Vec<(usize, u8)> {
        (0..self.size)
            .filter_map(|j| {
                let q = self.get(k, j);
                if q > 0 {
                    Some((j, q))
                } else {
                    None
                }
            })
            .collect()
    }

    // return nodes which are connected to k
    fn connected_to(&self, k: usize) -> Vec<(usize, u8)> {
        (0..self.size)
            .filter_map(|i| {
                let q = self.get(i, k);
                if q > 0 {
                    Some((i, q))
                } else {
                    None
                }
            })
            .collect()
    }

    // merge node A and B, leaving B disconnected
    fn merge(&mut self, a: usize, b: usize) {
        // list of nodes connecting from b
        // disconnect all of them from b
        // and connect all of them from a
        for (k, _) in &self.connected_from(b) {
            let n = self.disconnect(b, *k);
            self.connect(a, *k, n);
        }
        // disconnect nodes connected to b and connect them to a
        for (k, _) in &self.connected_to(b) {
            let n = self.disconnect(*k, b);
            // do not connect A to itself
            if *k != a {
                self.connect(*k, a, n);
            }
        }
    }

    fn reduce(&mut self, preserve: &[usize]) {
        loop {
            // remember if we merged or not this round
            let mut merged = false;
            for node in self.nodes() {
                // check node connections
                for (next, _) in self.connected_from(node) {
                    // do not merge forbidden nodes, leaf nodes or next is connected to node
                    if !preserve.contains(&next)
                        && !self.connected_from(next).is_empty()
                        && self.connected_from(next).len() == 1
                        && self.connected_to(next).len() == 1
                        && !self.connected(next, node)
                    {
                        self.merge(node, next);
                        merged = true;
                        continue;
                    }
                }
            }

            // break if no merge was done
            if !merged {
                break;
            }
        }
    }
}

use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

pub struct NamedGraph<T: Hash + Eq + Clone> {
    nodes_indices: HashMap<T, usize>,
    nodes_names: HashMap<usize, T>,
    next_index: usize,
    graph: BaseGraph,
}

impl<T: Hash + Eq + Clone> NamedGraph<T> {
    pub fn new(size: usize) -> Self {
        Self {
            nodes_indices: HashMap::new(),
            nodes_names: HashMap::new(),
            next_index: 0,
            graph: BaseGraph::new(size),
        }
    }

    #[inline]
    fn name_of(&self, k: usize) -> Option<&T> {
        self.nodes_names.get(&k)
    }

    #[inline]
    fn index_of(&self, name: &T) -> usize {
        *self.nodes_indices.get(name).unwrap()
    }

    fn index_of_or_create(&mut self, name: &T) -> usize {
        if let Some(&idx) = self.nodes_indices.get(name) {
            return idx;
        }

        self.next_index += 1;
        self.nodes_indices.insert(name.clone(), self.next_index);
        self.nodes_names.insert(self.next_index, name.clone());

        self.next_index
    }
}

impl<'a, T: Eq + Hash + Clone> Graph<'a, &'a T> for NamedGraph<T> {
    // iterate over nodes
    fn nodes(&'a self) -> Vec<&'a T> {
        self.graph
            .nodes()
            .into_iter()
            .filter_map(|k| self.name_of(k))
            .collect()
    }

    // connect n-times node i to node j
    fn connect(&mut self, i: &T, j: &T, n: u8) {
        let i = self.index_of_or_create(i);
        let j = self.index_of_or_create(j);

        self.graph.connect(i, j, n);
    }

    // disconnect node i to node j, return number of connections
    fn disconnect(&mut self, i: &T, j: &T) -> u8 {
        self.graph.disconnect(self.index_of(i), self.index_of(j))
    }

    // return nodes which are connected from k
    fn connected_from(&self, k: &T) -> Vec<(&T, u8)> {
        self.graph
            .connected_from(self.index_of(k))
            .into_iter()
            .map(|(k, q)| (self.name_of(k).unwrap(), q))
            .collect()
    }

    // return nodes which are connected to k
    fn connected_to(&self, k: &T) -> Vec<(&T, u8)> {
        self.graph
            .connected_to(self.index_of(k))
            .into_iter()
            .map(|(k, q)| (self.name_of(k).unwrap(), q))
            .collect()
    }

    // merge node A and B, leaving B disconnected
    //           Y
    //           \
    // * => A --> B => X
    //
    fn merge(&mut self, a: &T, b: &T) {
        self.graph.merge(self.index_of(a), self.index_of(b))
    }

    fn reduce(&mut self, preserve: &[&T]) {
        let preserve: Vec<usize> = preserve.iter().map(|k| self.index_of(k)).collect();
        self.graph.reduce(&preserve);
    }
}

pub fn write_dot<'a, NODE: Display + Clone>(
    graph: &'a impl Graph<'a, NODE>,
    mut w: impl std::io::Write,
) -> std::io::Result<()> {
    w.write_fmt(format_args!("digraph {{\n"))?;

    for node in graph.nodes() {
        let nodes = graph.connected_from(node.clone());
        if !nodes.is_empty() {
            //w.write_fmt(format_args!("{node} -> {{"))?;
            for (next, q) in nodes {
                w.write_fmt(format_args!("{node} -> {next} [label={q}]\n"))?;
            }
            //w.write_fmt(format_args!("}}\n"))?;
        }
    }

    w.write_fmt(format_args!("}}"))?;
    Ok(())
}

mod test {
    use super::*;

    use std::fs::File;

    #[test]
    fn graph1() {
        let mut g = BaseGraph::new(4);
        // 0 -> (1)
        g.connect(0, 1, 1);
        // 1 -> (2,3)
        g.connect(1, 2, 1);
        g.connect(1, 3, 1);

        g.reduce(&[]);

        assert_eq!(g.connected_from(0), vec![(2, 1), (3, 1)]);
        assert_eq!(g.connected_from(1), vec![]);
    }

    #[test]
    fn graph2() {
        let mut g = BaseGraph::new(12);
        // 0 -> (1,2)
        g.connect(0, 1, 1);
        g.connect(0, 2, 1);
        // 1 -> (3,4)
        g.connect(1, 3, 1);
        g.connect(1, 4, 1);
        // 2 -> (5,6)
        g.connect(2, 5, 1);
        g.connect(2, 6, 1);
        // 3 -> (7,8)
        g.connect(3, 7, 1);
        g.connect(3, 8, 1);
        // 4 -> 9
        g.connect(4, 9, 1);
        // 5 -> 10
        g.connect(5, 10, 1);

        g.reduce(&[]);

        assert_eq!(
            g.connected_from(0),
            vec![(6, 1), (7, 1), (8, 1), (9, 1), (10, 1)]
        );
    }

    #[test]
    fn graph2_preserve() {
        let mut g = BaseGraph::new(12);
        // 0 -> (1,2)
        g.connect(0, 1, 1);
        g.connect(0, 2, 1);
        // 1 -> (3,4)
        g.connect(1, 3, 1);
        g.connect(1, 4, 1);
        // 2 -> (5,6)
        g.connect(2, 5, 1);
        g.connect(2, 6, 1);
        // 3 -> (7,8)
        g.connect(3, 7, 1);
        g.connect(3, 8, 1);
        // 4 -> 9
        g.connect(4, 9, 1);
        // 5 -> 10
        g.connect(5, 10, 1);

        g.reduce(&[3]);

        assert_eq!(g.connected_from(0), vec![(3, 1), (6, 1), (9, 1), (10, 1)]);
        assert_eq!(g.connected_from(3), vec![(7, 1), (8, 1)]);
    }

    #[test]
    fn graph3() {
        let mut g = BaseGraph::new(10);
        // 0 -> (1)
        g.connect(0, 1, 1);
        // 1 -> (2,3)
        g.connect(1, 2, 1);
        g.connect(1, 3, 1);
        // 2 -> 4
        g.connect(2, 4, 1);
        // 3 -> 4
        g.connect(3, 4, 1);

        g.reduce(&[]);

        assert_eq!(g.connected_from(0), vec![(4, 2)]);
    }

    #[test]
    fn graph4() {
        let mut g = BaseGraph::new(10);
        // 0 -> 1,3
        g.connect(0, 1, 1);
        g.connect(0, 3, 1);
        // 1 -> 2
        g.connect(1, 2, 1);
        // 2 -> 3
        g.connect(2, 3, 1);

        g.reduce(&[1]);

        assert_eq!(g.connected_from(0), vec![(1, 1), (3, 1)]);
        assert_eq!(g.connected_from(1), vec![(3, 1)]);
    }

    #[test]
    fn named1() {
        let mut g = NamedGraph::<String>::new(10);

        g.connect(&"A".into(), &"B".into(), 1);
        g.connect(&"A".into(), &"C".into(), 1);
        g.connect(&"A".into(), &"D".into(), 1);
        g.connect(&"C".into(), &"X".into(), 1);
        g.connect(&"D".into(), &"X".into(), 1);

        write_dot(&g, File::create("named1.dot").unwrap()).unwrap();
    }

    #[test]
    fn named2() {
        let mut g = NamedGraph::<String>::new(20);
        g.connect(&"svr".into(), &"aaa".into(), 1);
        g.connect(&"svr".into(), &"bbb".into(), 1);
        g.connect(&"aaa".into(), &"fft".into(), 1);
        g.connect(&"fft".into(), &"ccc".into(), 1);
        g.connect(&"bbb".into(), &"tty".into(), 1);
        g.connect(&"tty".into(), &"ccc".into(), 1);
        g.connect(&"ccc".into(), &"ddd".into(), 1);
        g.connect(&"ccc".into(), &"eee".into(), 1);
        g.connect(&"ddd".into(), &"hub".into(), 1);
        g.connect(&"hub".into(), &"fff".into(), 1);
        g.connect(&"eee".into(), &"dac".into(), 1);
        g.connect(&"dac".into(), &"fff".into(), 1);
        g.connect(&"fff".into(), &"ggg".into(), 1);
        g.connect(&"fff".into(), &"hhh".into(), 1);
        g.connect(&"ggg".into(), &"out".into(), 1);
        g.connect(&"hhh".into(), &"out".into(), 1);
        write_dot(&g, File::create("named2.dot").unwrap()).unwrap();
        g.reduce(&[&"svr".into(), &"fft".into(), &"dac".into(), &"out".into()]);
        write_dot(&g, File::create("named2_reduced.dot").unwrap()).unwrap();
    }
}
