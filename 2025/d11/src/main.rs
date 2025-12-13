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

struct Factory {
    // list of devices
    devices: HashMap<Name, Vec<Name>>,
}

impl Factory {
    fn from_input(input: &str) -> Self {
        // create a vec of (name, outputs)
        let mut devices: Vec<(&str, Vec<&str>)> = input
            .trim()
            .split('\n')
            .map(|line| {
                let mut items = line.split_whitespace();
                let name = items.next().unwrap().trim_end_matches(':');
                (name, items.collect())
            })
            .collect();

        // push "out" as last device, connected to nothing
        devices.push(("out", vec![]));

        let devices = devices
            .into_iter()
            .map(|(name, outputs)| {
                (
                    name.into(),
                    outputs.into_iter().map(|name| name.into()).collect(),
                )
            })
            .collect();

        Self { devices }
    }

    /// A lot of nodes are "direct"
    /// which they goes only to one node and can be removed
    ///          E\
    /// * => B --> C => D
    /// can reduce to
    ///    E\
    /// * => B => D
    fn reduce_graph(&mut self) {
        let forbidden: HashSet<Name> = vec!["svr".into(), "fft".into(), "dac".into(), "out".into()]
            .into_iter()
            .collect();
        // retain devices that leads to only one node
        let keys: Vec<_> = self.devices.keys().copied().collect();
        for name in keys {
            // if device was not reduced
            if self.devices.get(&name).is_some() && self.devices[&name].len() == 1 {
                // only output
                let next = self.devices[&name][0];
                eprintln!("{name} {next}");
                // do not remove any important nodes
                if !forbidden.contains(&next) {
                    // find devices in graph which point to this one and replace

                    // move next devices outputs to this one
                    let outs = self.devices.remove(&next).unwrap();
                    self.devices.insert(name, outs);
                }
            }
        }
    }

    /// count all paths leading from A to B
    fn count_paths(&mut self, a: &Name, b: &Name) -> usize {
        // starting search at A
        let mut open = vec![*a];

        let mut npaths = 0;
        let mut t = 0;
        // pop next node to visit
        while let Some(nid) = open.pop() {
            // check if we reached B
            if nid == *b {
                // count this path and do not descend as "out" as no outputs
                npaths += 1;
                continue;
            }
            // visit connect nodes
            for id in self.devices.get(&nid).unwrap() {
                // only descend if node was not visited
                open.push(*id)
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
    f.count_paths(&"you".into(), &"out".into())
}

#[allow(unused)]
fn puzzle2(input: &str) -> usize {
    let mut f = Factory::from_input(input);

    eprintln!("before reduce {}", f.devices.len());
    f.reduce_graph();
    eprintln!("after reduce {}", f.devices.len());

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
