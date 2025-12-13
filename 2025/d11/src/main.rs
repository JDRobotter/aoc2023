use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    io::Read,
};

fn main() -> Result<(), std::io::Error> {
    let mut input = "".into();
    std::fs::File::open("input")?.read_to_string(&mut input)?;
    dbg!(puzzle1(&input));
    dbg!(puzzle2(&input));
    Ok(())
}

#[derive(PartialEq, Eq, Hash, Copy, Clone)]
struct Name([u8; 3]);

impl From<&str> for Name {
    fn from(s: &str) -> Self {
        // cannot fail
        Name(s.as_bytes().try_into().unwrap())
    }
}

impl Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(unsafe { std::str::from_utf8_unchecked(&self.0) })?;
        Ok(())
    }
}

struct Graph {
    size: usize,
    m: Vec<u8>,
}

impl Graph {
    fn new(size: usize) -> Self {
        // create an empty connection matrix
        Self {
            size,
            m: vec![0; size * size],
        }
    }

    // show connection matrix
    fn show(&self) {
        for chunk in self.m.chunks(self.size) {
            let mut w = String::new();
            for q in chunk {
                w.push_str(&format!("{q:02}"));
            }
            eprintln!("{w}");
        }
    }

    // iterate over nodes
    fn nodes(&self) -> Vec<usize> {
        (0..self.size).collect()
    }

    // set value to matrix at given coordinates
    fn set(&mut self, x: usize, y: usize, q: u8) {
        self.m[x + y * self.size] = q;
    }

    // add value to matrix at given coordinates
    fn add(&mut self, x: usize, y: usize, dq: i8) {
        self.m[x + y * self.size].checked_add_signed(dq).unwrap();
    }

    fn get(&self, x: usize, y: usize) -> u8 {
        self.m[x + y * self.size]
    }

    // connect n-times node i to node j
    fn connect(&mut self, i: usize, j: usize, n: u8) {
        self.add(i, j, n as i8);
    }

    // disconnect node i to node j, return number of connections
    fn disconnect(&mut self, i: usize, j: usize) -> u8 {
        let n = self.get(i, j);
        self.set(i, j, 0);
        n
    }

    // return nodes which are connected from k
    fn connected_from(&self, k: usize) -> Vec<(usize, u8)> {
        (0..self.size)
            .filter_map(|j| {
                let q = self.get(k, j);
                if q > 0 { Some((j, q)) } else { None }
            })
            .collect()
    }

    // return nodes which are connected to k
    fn connected_to(&self, k: usize) -> Vec<(usize, u8)> {
        (0..self.size)
            .filter_map(|i| {
                let q = self.get(i, k);
                if q > 0 { Some((i, q)) } else { None }
            })
            .collect()
    }

    // merge node A and B, leaving B disconnected
    //           Y
    //           \
    // * => A --> B => X
    //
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
            // do not disconnect A itself
            if *k != a {
                let n = self.disconnect(*k, b);
                self.connect(*k, a, n);
            }
        }
    }
}

struct Factory {
    // list of devices
    devices: Vec<Name>,
    // connections graph
    graph: Graph,
}

impl Factory {
    fn from_input(input: &str) -> Self {
        // create a vec of (name, outputs)
        let mut items: Vec<(Name, Vec<Name>)> = input
            .trim()
            .split('\n')
            .map(|line| {
                let mut items = line.split_whitespace();
                let name = items.next().unwrap().trim_end_matches(':');
                (name.into(), items.map(|s| s.into()).collect())
            })
            .collect();

        // push "out" as last device, connected to nothing
        items.push(("out".into(), vec![]));

        // store devices
        let devices: Vec<_> = items.iter().map(|(name, _)| *name).collect();

        let n = devices.len();
        let mut graph = Graph::new(n);
        // build graph connections
        for i in 0..n {
            // get outputs of node k
            let (_, nodes) = &items[i];
            for node in nodes {
                // find node index in devices
                let j = devices.iter().position(|n| n == node).unwrap();
                graph.connect(i, j);
            }
        }

        Self { devices, graph }
    }

    // return index of node in graph from its name
    fn index(&self, name: &Name) -> usize {
        self.devices.iter().position(|n| n == name).unwrap()
    }

    // return name of node in graph from its index
    fn name(&self, k: usize) -> Name {
        self.devices[k]
    }

    /// A lot of nodes are "direct"
    /// which they goes only to one node and can be removed
    ///          E\
    /// * => B --> C => D
    /// can reduce to
    ///    E\
    /// * => B => D
    fn reduce_graph(&mut self, forbidden: Vec<usize>) -> usize {
        let mut merges = 0;
        // retain devices that leads to only one node
        loop {
            for node in self.graph.nodes() {
                // do not process any important nodes
                if forbidden.contains(&node) {
                    continue;
                };
                // check node connections
                let nexts = self.graph.connected_from(node);
                if nexts.len() == 1 {
                    // only output
                    let next = nexts[0];
                    // do not merge any important node
                    if !forbidden.contains(&next) {
                        // merge both nodes
                        self.graph.merge(node, next);
                        merges += 1;
                        continue;
                    }
                }
            }
            break;
        }
        merges
    }

    /// count all paths leading from A to B
    fn count_paths(&mut self, a: &Name, b: &Name) -> usize {
        // starting search at A
        let mut open = vec![self.index(a)];
        // stop searching at B
        let end = self.index(b);

        let mut npaths = 0;
        let mut t = 0;
        // pop next node to visit
        while let Some(nid) = open.pop() {
            // check if we reached B
            if nid == end {
                // count this path and do not descend as "out" as no outputs
                npaths += 1;
                continue;
            }
            // visit connected nodes
            for id in self.graph.connected_from(nid) {
                open.push(id)
            }
            t += 1;
            if t % 10000000 == 0 {
                eprintln!("{}", open.len());
            }
        }

        eprintln!("{a}->{b} n={npaths}");
        npaths
    }
}

fn puzzle1(input: &str) -> usize {
    let mut f = Factory::from_input(input);
    f.reduce_graph(vec![f.index(&"you".into()), f.index(&"out".into())]);
    f.count_paths(&"you".into(), &"out".into())
}

#[allow(unused)]
fn puzzle2(input: &str) -> usize {
    let mut f = Factory::from_input(input);

    let mn = f.reduce_graph(vec![
        f.index(&"svr".into()),
        f.index(&"fft".into()),
        f.index(&"dac".into()),
        f.index(&"out".into()),
    ]);
    eprintln!("{} merges / {} nodes", mn, f.graph.size);

    // there is two possible to go from svr to out:
    // - svr,fft,dac,out
    // - svr,dac,fft,out
    let mut na = 1;
    na *= f.count_paths(&"svr".into(), &"fft".into());
    na *= f.count_paths(&"fft".into(), &"dac".into());
    na *= f.count_paths(&"dac".into(), &"out".into());

    let mut nb = 1;
    nb *= f.count_paths(&"svr".into(), &"dac".into());
    nb *= f.count_paths(&"dac".into(), &"fft".into());
    nb *= f.count_paths(&"fft".into(), &"out".into());

    eprintln!("pz2 {na} {nb}");
    na + nb
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn example1() {
        let input = "
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out
            ";

        assert_eq!(puzzle1(input), 5);
    }

    #[test]
    fn example2() {
        let input = "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";
        assert_eq!(puzzle2(input), 2);
    }

    #[test]
    fn good_part1() {
        let mut input = "".into();
        std::fs::File::open("input")
            .unwrap()
            .read_to_string(&mut input)
            .unwrap();
        assert_eq!(puzzle1(&input), 683);
    }

    #[ignore]
    #[test]
    fn good_part2() {
        let mut input = "".into();
        std::fs::File::open("input")
            .unwrap()
            .read_to_string(&mut input)
            .unwrap();
        //let mut tf = TileFloor::from_input(&input);
        //assert_eq!(tf.largest_rectangle_non_empty(), 1501292304);
    }
}
