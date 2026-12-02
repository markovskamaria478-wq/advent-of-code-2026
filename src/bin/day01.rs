use std::{collections::HashMap, fs};

fn main() {
    let path = "inputs/day01.txt";
    let mut contents = String::new();
    match fs::read_to_string(path) {
        Ok(input) => {
            contents = input;
            println!("Read {} bytes", contents.len())
        }
        Err(err) => eprintln!("Failed to read {}: {}", path, err),
    }
    let mut ids: Vec<u32> = contents
        .trim()
        .split('\n')
        .into_iter()
        .map(|s| {
            s.trim()
                .parse::<u32>()
                .unwrap_or_else(|err| panic!("Expected a valid u32: {err}"))
        })
        .collect();
    ids.sort();
    let mut ids_wo_dublicates = ids.clone();
    ids_wo_dublicates.dedup();
    let mut count_ids: HashMap<u32, u32> =
        ids_wo_dublicates.into_iter().map(|id| (id, 0)).collect();
    let mut top1 = (0, 0);
    let mut top2 = (0, 0);
    let mut top3 = (0, 0);
    for &id in &ids {
        if let Some(count) = count_ids.get_mut(&id) {
            *count += 1;
        }
    }
    for (&key, &val) in &count_ids {
        if val > top1.1 {
            top3 = top2;
            top2 = top1;
            top1 = (key, val);
            continue;
        }
        if val > top2.1 {
            top3.1 = top2.1;
            top2 = (key, val);
            continue;
        }
        if val > top3.1 {
            top3 = (key, val);
        }
    }
    let mut least1 = top3;
    let mut least2 = top2;
    let mut least3 = top1;
    for (&key, &val) in &count_ids {
        if val < least1.1 {
            least3 = least2;
            least2 = least1;
            least1 = (key, val);
            continue;
        }
        if val < least2.1 {
            least3 = least2;
            least2 = (key, val);
            continue;
        }
        if val < least3.1 {
            least3 = (key, val);
        }
    }
    println!(
        "Three ids which appear most often: {}, {}, {}",
        top1.0, top2.0, top3.0
    );
    if let Some(mul1) = top1.0.checked_mul(top2.0) {
        if let Some(mul2) = mul1.checked_mul(top3.0) {
            println!("The multiplication of the most frequent ids: {}", mul2);
        }
    }

    println!(
        "Three ids which appear least often: {}, {}, {}",
        least1.0, least2.0, least3.0
    );
    if let Some(mul1) = least1.0.checked_mul(least2.0) {
        if let Some(mul2) = mul1.checked_mul(least3.0) {
            println!("The multiplication of the most frequent ids: {}", mul2);
        }
    }
}
