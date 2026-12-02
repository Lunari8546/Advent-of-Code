use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

// Remove the Reverses for least often numbers.
fn main() {
    let input = include_str!("input.txt");

    let mut counts: HashMap<i64, usize> = HashMap::new();

    for line in input.lines() {
        *counts.entry(line.parse().unwrap()).or_default() += 1;
    }

    let mut heap: BinaryHeap<Reverse<(usize, i64)>> = BinaryHeap::new();

    for (&num, &count) in &counts {
        heap.push(Reverse((count, num)));

        if heap.len() > 3 {
            heap.pop();
        }
    }

    let total: i64 = heap.into_iter().map(|Reverse((_, num))| num).product();

    println!("{total}");
}
