use std::collections::BTreeMap;

fn first_hits(n: usize, target: i32) -> Vec<u64> {
    let mut live = BTreeMap::from([(0, 1u64)]);
    let mut hits = vec![0; n + 1];
    for (t, hit_count) in hits.iter_mut().enumerate().skip(1) {
        let mut upcoming = BTreeMap::new();
        for (x, count) in live {
            for y in [x - 1, x + 1] {
                if y == target {
                    *hit_count += count << (n - t);
                } else {
                    *upcoming.entry(y).or_insert(0) += count;
                }
            }
        }
        live = upcoming;
    }
    assert_eq!(hits.iter().sum::<u64>() + live.values().sum::<u64>(), 1u64 << n);
    hits
}

fn brute(n: usize, target: i32) -> Vec<u64> {
    let mut hits = vec![0; n + 1];
    for mask in 0..(1usize << n) {
        let mut x = 0;
        for (j, count) in hits.iter_mut().skip(1).enumerate() {
            x += if mask & (1 << j) == 0 { -1 } else { 1 };
            if x == target {
                *count += 1;
                break;
            }
        }
    }
    hits
}

fn main() {
    let mut cases = 0;
    for n in 0..=12 {
        for target in 1..=(n as i32 + 2) {
            assert_eq!(first_hits(n, target), brute(n, target));
            cases += 1;
        }
    }
    let result = first_hits(4, 2);
    assert_eq!(result, [0, 0, 4, 0, 2]);
    println!("walk_cases={cases} target2_horizon4_first_hit={}/16", result.iter().sum::<u64>());
}
