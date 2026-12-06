use itertools::Itertools;
use std::{convert::Infallible, str::FromStr};

#[derive(Clone)]
struct RingBuffer<T> {
    data: Vec<T>,
    current: usize,
}

impl<T> RingBuffer<T> {
    pub fn new(data: Vec<T>) -> Self {
        RingBuffer { data, current: 0 }
    }
}

impl<T: Copy> Iterator for RingBuffer<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        let return_value = self.data[self.current];
        self.current += 1;
        if self.current == self.data.len() {
            self.current = 0;
        }
        Some(return_value)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Operation {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Operation {
    const fn all() -> [Operation; 6] {
        [
            Operation::R,
            Operation::O,
            Operation::Y,
            Operation::G,
            Operation::B,
            Operation::V,
        ]
    }
}

impl From<char> for Operation {
    fn from(input: char) -> Operation {
        match input {
            'r' => Operation::R,
            'o' => Operation::O,
            'y' => Operation::Y,
            'g' => Operation::G,
            'b' => Operation::B,
            'v' => Operation::V,
            _ => panic!("invalid char"),
        }
    }
}

impl FromStr for Program {
    type Err = Infallible;
    fn from_str(input: &str) -> Result<Program, Infallible> {
        let mut lines = Vec::new();
        for ch in input.trim().chars() {
            if ch == '?' {
                lines.push(None)
            } else {
                lines.push(Some(Operation::from(ch)))
            }
        }

        Ok(Program { lines })
    }
}

struct Program {
    lines: Vec<Option<Operation>>,
}

impl Program {
    pub fn matches(&self, line: &Vec<&Operation>) -> bool {
        let rb = RingBuffer::new(line.clone());
        for (p, l) in self.lines.iter().zip(rb) {
            let result = match p {
                Some(p) => p == l,
                None => true,
            };

            if !result {
                return false;
            }
        }

        true
    }

    pub fn find_match(&self) -> Option<Vec<Option<Operation>>> {
        'a: for size in 1..=self.lines.len() {
            let mut mask = vec![None; size];
            for (i, l) in self.lines.iter().enumerate() {
                if let Some(l) = l {
                    if let Some(entry) = mask
                        .get(i % size)
                        .expect("it should be in the mask because of the mod")
                    {
                        if entry != l {
                            continue 'a;
                        }
                    }
                    mask[i % size] = Some(*l)
                } else {
                    continue;
                }
            }

            return Some(mask);
        }

        None
    }
}

pub fn line_from_str(line: &str) -> Vec<Operation> {
    let mut lines = Vec::new();
    for ch in line.trim().chars() {
        lines.push(Operation::from(ch))
    }
    lines
}

pub fn day04a_one(program: &str) -> Option<usize> {
    let program: Program = program.parse().unwrap();
    let found = program.find_match();

    if let Some(found) = found {
        return Some(found.len());
    } else {
        return None;
    }
}

fn day04a(input: &str) -> usize {
    let mut score = 0;
    for line in input.trim().lines() {
        if let Some(found) = day04a_one(line) {
            score += found;
        } else {
            panic!("BUG! {}", line);
        }
    }
    score
}

#[test]
fn day04a_test() {
    let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(16, day04a(input));

    let input = "r??bb";
    assert_eq!(Some(5), day04a_one(input));

    let input = std::fs::read_to_string("./data/day04.txt").unwrap();
    assert_eq!(7956, day04a(&input));
}

#[test]
fn day04b_test() {
    let input = std::fs::read_to_string("./data/day04.txt").unwrap();
    let input = input.lines().join("");
    assert_eq!(1768, day04a(&input));
}
