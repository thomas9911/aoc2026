use std::cmp::Reverse;
use std::collections::BTreeMap;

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

    let mut collection: Vec<_> = counter.into_iter().collect();

    match max_or_min {
        MaxOrMin::Max => collection.sort_by_key(|(_, x)| Reverse(*x)),
        MaxOrMin::Min => collection.sort_by_key(|(_, x)| *x),
    }

    let mut score = 1;
    for (id, _) in collection.iter().take(3) {
        score *= id;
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
