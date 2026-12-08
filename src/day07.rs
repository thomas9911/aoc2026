use std::collections::HashMap;

#[derive(Debug)]
struct Line<'a> {
    label: &'a str,
    ins: Instruction<'a>,
}

impl<'a> Line<'a> {
    fn new(label: &'a str, ins: Instruction<'a>) -> Self {
        Line { label, ins }
    }
}

#[derive(Debug)]
enum Instruction<'a> {
    At(i64, i64),
    From(&'a str, i64, i64),
    Between(&'a str, &'a str),
}

fn parse_coord(input: &str) -> (i64, i64) {
    let (left, right) = input.split_once(",").unwrap();
    (left.parse().unwrap(), right.parse().unwrap())
}

fn parse_line<'a>(line: &'a str) -> Line<'a> {
    let words: Vec<_> = line.split(' ').collect();

    match words.as_slice() {
        [label, "is", "at", coord] => {
            let (a, b) = parse_coord(coord);
            Line::new(label, Instruction::At(a, b))
        }
        [label, "is", "between", label_a, "and", label_b] => {
            Line::new(label, Instruction::Between(label_a, label_b))
        }
        [label_a, "is", coord, "from", label_b] => {
            let (a, b) = parse_coord(coord);
            Line::new(label_a, Instruction::From(label_b, a, b))
        }
        _ => panic!(),
    }
}

fn inner<'a>(found: &Line<'a>, lookup: &HashMap<&'a str, &Line<'a>>) -> (i64, i64) {
    match &found.ins {
        Instruction::Between(label_a, label_b ) => {
            let a = inner(lookup.get(label_a).unwrap(), lookup);
            let b = inner(lookup.get(label_b).unwrap(), lookup);

            ((a.0+b.0)/2, (a.1+b.1)/2)
        },
        Instruction::At(x, y ) => {
            (*x, *y)
        },
        Instruction::From(label, x, y) => {
            if let Some(found) = lookup.get(label) {
                let found = inner(found, lookup);

                (found.0+x, found.1+y)
            } else {
                // we need to get the position some way else. Scan for betweens ?
                panic!("label: {label} not found")
            }
        },
    }
}

fn day06(input: &str, magic: &str) -> String {
    let mut instructions = Vec::new();
    for line in input.trim().lines() {
        instructions.push(parse_line(line));
    }

    // dbg!(&instructions);

    let mut found = instructions.iter().find(|x| x.label == magic).unwrap();

    let lookup: HashMap<_, _> = instructions.iter().map(|x| (x.label, x)).collect();

    // loop {
    //     // match &found.ins {
    //     //     Instruction::Between(label_a, label_b ) => {
    //     //         let a = lookup.get(label_a).unwrap();
    //     //         dbg!(a);
    //     //         let b = lookup.get(label_b).unwrap();
    //     //     },
    //     //     Instruction::At(x, y ) => {
    //     //         (x, y)
    //     //     },
    //     //     Instruction::From(label, x, y) => {},
    //     // }
    //     inner(found, lookup)

    //     break;
    // }
    let f = inner(found, &lookup);


    format!("{},{}", f.0, f.1)
}

#[test]
fn day06_testing() {
    let input = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    assert_eq!("10185,13797", day06(input, "SHOVEL"));

    let input = std::fs::read_to_string("./data/day07.txt").unwrap();
    assert_eq!("11864,12266", day06(&input, "SHOVEL"));
    assert_eq!("11864,12266", day06(&input, "X"));

}
