use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
    io::Read,
    ops::ControlFlow,
};

use utils::graph::{Graph, NamedGraph, write_dot};

fn main() -> Result<(), std::io::Error> {
    let mut input = "".into();
    std::fs::File::open("input")?.read_to_string(&mut input)?;
    //dbg!(puzzle1(&input));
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

impl std::fmt::Debug for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(unsafe { std::str::from_utf8_unchecked(&self.0) })?;
        Ok(())
    }
}

struct Factory {
    // connections graph
    graph: NamedGraph<Name>,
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

        let mut graph = NamedGraph::new(items.len() + 1);
        // build graph connections
        for (name, nodes) in items {
            // get outputs of node k
            for node in nodes {
                // find node index in devices
                graph.connect(&name, &node, 1);
            }
        }

        Self { graph }
    }

    fn reduce_graph(&mut self, forbidden: &[&Name]) {
        self.graph.reduce(forbidden)
    }

    /// find one path leading from A to B, searching in reverse
    fn count_paths_recursive(
        &self,
        visited: &mut HashMap<Name, usize>,
        a: &Name,
        b: &Name,
    ) -> usize {
        // if we reached target recurse back
        if a == b {
            return 1;
        }

        // count paths found from this node to end
        let mut found = 0;
        // descend into all nodes connected to B
        for (prev, _) in self.graph.connected_to(b) {
            // if next node was already visited add number of paths to start from this node
            if let Some(q) = visited.get(prev) {
                found += q;
            } else {
                // descend into node, increment found nodes
                found += self.count_paths_recursive(visited, a, prev);
            }
        }

        // mark number of found paths to end on this node
        visited.insert(*b, found);

        // return number of paths found from this node to A
        return found;
    }

    /// count all paths leading from A to B
    fn count_paths(&mut self, a: &Name, b: &Name) -> usize {
        let npaths = self.count_paths_recursive(&mut HashMap::new(), a, b);
        eprintln!("{a}->{b} n={npaths}");
        npaths
    }
}

fn puzzle1(input: &str) -> usize {
    let mut f = Factory::from_input(input);
    f.reduce_graph(&[&"you".into(), &"out".into()]);
    f.count_paths(&"you".into(), &"out".into())
}

#[allow(unused)]
fn puzzle2(input: &str) -> usize {
    let mut f = Factory::from_input(input);
    //let mn = f.reduce_graph(&[&"svr".into(), &"fft".into(), &"dac".into(), &"out".into()]);

    write_dot(&f.graph, &mut std::fs::File::create("puzzle2.dot").unwrap());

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
