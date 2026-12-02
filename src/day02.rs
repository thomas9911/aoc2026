use std::collections::HashMap;
use std::collections::hash_map::Entry;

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

fn find_next_iter<'a>(iter: &mut impl Iterator<Item = (usize, char)>, needle: &char) -> usize {
    let found = iter
        .find(|(_, ch)| ch == needle)
        .map(|(i, _)| i)
        .expect("ringbuffer is infinite iterator, we will find a next, or the needle is invalid");

    if found == 0 {
        // we found ourselves, we have to find the next
        iter.next();
        return find_next_iter(iter, needle);
    }

    found
}

pub fn day02a(input: &str) -> usize {
    let rb = RingBuffer::new(vec!['r', 'o', 'y', 'g', 'b', 'v']);

    let mut iter = rb.enumerate();

    let mut latest = None;
    for current in input.chars() {
        latest = Some(find_next_iter(&mut iter, &current))
    }

    latest.expect("the input is empty")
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
        for option in counter.keys() {
            let mut my_iter = iter.clone();
            let now = find_next_iter(&mut my_iter, option);

            if let Some((current_max, _, _)) = max
                && current_max > now
            {
                // keep the current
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
fn day02a_test() {
    assert_eq!(day02a("obbvb"), 16);
    assert_eq!(day02a("roygbv"), 11);
    assert_eq!(day02a("vbgyor"), 30);
    assert_eq!(day02a("vvvvvv"), 35);
    let data = std::fs::read_to_string("data/day02.txt").unwrap();
    assert_eq!(day02a(data.trim()), 3384);
}

#[test]
fn day02b_test() {
    assert_eq!(day02b("rybryb"), 32);
    assert_eq!(day02b("vrvbvg"), 33);
    assert_eq!(day02b("groovyyoyo"), 55);
    assert_eq!(day02b("roygbvroygbvroygbv"), 103);
    let data = std::fs::read_to_string("data/day02.txt").unwrap();
    assert_eq!(day02b(data.trim()), 5587);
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
