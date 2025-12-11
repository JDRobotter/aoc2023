use std::{collections::HashMap, io::Read};

fn main() -> Result<(), std::io::Error> {
    let mut input = "".into();
    std::fs::File::open("input")?.read_to_string(&mut input)?;
    dbg!(puzzle1(&input));
    //dbg!(puzzle2(&input));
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

    /// count all paths leading from A to B
    fn count_paths(&self, a: &Name, b: &Name) -> usize {
        // starting search at A
        let mut open = vec![*a];

        let mut npaths = 0;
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
                // we assume no loops in input and continue descending
                open.push(*id)
            }
        }

        npaths
    }
}

fn puzzle1(input: &str) -> usize {
    let f = Factory::from_input(input);
    f.count_paths(&"you".into(), &"out".into())
}

#[allow(unused)]
fn puzzle2(input: &str) -> usize {
    todo!()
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
