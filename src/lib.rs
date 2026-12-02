use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};

pub enum MaxOrMin {
    Max,
    Min,
}

pub fn day01(max_or_min: MaxOrMin) -> u64 {
    let data = std::fs::read_to_string("data/day01.txt").unwrap();
    let mut counter = BTreeMap::new();
    for line in data.trim().lines() {
        let id = line.parse::<u64>().unwrap();
        counter.entry(id).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut collection = Vec::from_iter(counter.into_iter());

    match max_or_min {
        MaxOrMin::Max => collection.sort_by_key(|(_, x)| Reverse(*x)),
        MaxOrMin::Min => collection.sort_by_key(|(_, x)| *x),
    }

    collection.iter().take(3).map(|(x, _)| x).product()
}

#[derive(Clone)]
struct RingBuffer {
    data: Vec<char>,
    current: usize,
}

impl RingBuffer {
    pub fn new(data: Vec<char>) -> Self {
        RingBuffer { data, current: 0 }
    }
}

impl Iterator for RingBuffer {
    type Item = char;
    fn next(&mut self) -> Option<Self::Item> {
        let return_value = self.data[self.current];
        self.current += 1;
        if self.current == self.data.len() {
            self.current = 0;
        }
        Some(return_value)
    }
}

pub fn day02a(input: &str) -> usize {
    let rb = RingBuffer::new(vec!['r', 'o', 'y', 'g', 'b', 'v']);

    let mut iter = rb.enumerate();

    let mut latest = None;
    for current in input.chars() {
        let mut now = iter.find(|(_, ch)| ch == &current).map(|(i, _)| i).unwrap();
        if now == 0 {
            // we have to find the next
            iter.next();
            now = iter.find(|(_, ch)| ch == &current).map(|(i, _)| i).unwrap();
        }
        latest = Some(now)
    }

    latest.unwrap()
}

pub fn day02b(input: &str) -> usize {
    let rb = RingBuffer::new(vec!['r', 'o', 'y', 'g', 'b', 'v']);

    let mut iter = rb.enumerate();

    let mut counter = HashMap::new();
    for ch in input.chars() {
        counter.entry(ch).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut score = 1;

    while !counter.is_empty() {
        let mut max = None;
        for option in counter
            .iter()
            .filter_map(|(k, v)| if v == &0 { None } else { Some(k) })
        {
            let mut my_iter = iter.clone();

            let mut now = my_iter
                .find(|(_, ch)| ch == option)
                .map(|(i, _)| i)
                .unwrap();

            if now == 0 {
                // we have to find the next
                my_iter.next();
                now = my_iter
                    .find(|(_, ch)| ch == option)
                    .map(|(i, _)| i)
                    .unwrap();
            }

            if let Some((current_max, _, _)) = max {
                if current_max < now {
                    max = Some((now, option, my_iter))
                }
            } else {
                max = Some((now, option, my_iter))
            }
        }

        if let Some((new_score, new_option, new_iter)) = max {
            score = new_score;
            iter = new_iter;
            match counter.entry(*new_option).and_modify(|x| *x -= 1) {
                Entry::Occupied(entry) => {
                    if entry.get() == &0 {
                        entry.remove();
                    }
                }
                _ => {}
            }
        }
    }

    score
}

#[test]
fn day01a_test() {
    assert_eq!(day01(MaxOrMin::Max), 281965740);
}

#[test]
fn day01b_test() {
    assert_eq!(day01(MaxOrMin::Min), 143638748);
}

#[test]
fn day02a_testing_test() {
    assert_eq!(day02a("obbvb"), 16);
    assert_eq!(day02a("roygbv"), 11);
    assert_eq!(day02a("vbgyor"), 30);
    assert_eq!(day02a("vvvvvv"), 35);
    let data = std::fs::read_to_string("data/day02.txt").unwrap();
    assert_eq!(day02a(data.trim()), 3384);
}

#[test]
fn day02b_testing_test() {
    assert_eq!(day02b("rybryb"), 32);
    assert_eq!(day02b("vrvbvg"), 33);
    assert_eq!(day02b("groovyyoyo"), 55);
    assert_eq!(day02b("roygbvroygbvroygbv"), 103);
    let data = std::fs::read_to_string("data/day02.txt").unwrap();
    assert_eq!(day02b(data.trim()), 3384);
}

#[test]
fn ringbuffer_test() {
    let mut rb = RingBuffer::new(vec!['a', 'b', 'c', 'd', 'e']);

    assert_eq!('a', rb.next().unwrap());
    assert_eq!('b', rb.next().unwrap());
    assert_eq!('c', rb.next().unwrap());
    assert_eq!('d', rb.next().unwrap());
    assert_eq!('e', rb.next().unwrap());
    assert_eq!('a', rb.next().unwrap());
    assert_eq!('b', rb.next().unwrap());
    assert_eq!('c', rb.next().unwrap());
    assert_eq!('d', rb.next().unwrap());
    assert_eq!('e', rb.next().unwrap());
}
