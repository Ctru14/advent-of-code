use std::collections::HashMap;

pub(crate) fn solve_day1() {
    // Get the input: List of IDs
    let input = include_str!("day1-test.txt").trim();
    let split = input.split("\n");

    let ids: Vec<u32> = split
        .map(|s| u32::from_str_radix(s.trim(), 10).unwrap())
        .collect();

    // Part 1: Get the 3 most common IDs to identify gizmos, contraptions, and apparatuses
    let sorted_ids: Vec<(u32, u32)> = get_sorted_ids_by_occurrence(&ids);
    let count = sorted_ids.len();

    let most_common_ids: [u32; 3] = [
        sorted_ids[count - 3].0,
        sorted_ids[count - 2].0,
        sorted_ids[count - 1].0,
    ];
    let most_common_product = most_common_ids[0] * most_common_ids[1] * most_common_ids[2];
    println!("3 most common IDs: {:?}", most_common_ids);
    println!("Product: {}", most_common_product); // 609261609

    // Part 2: 3 least common ids to identify thingamabobs, thingamajigs, and screws
    let least_common_ids: [u32; 3] = [sorted_ids[0].0, sorted_ids[1].0, sorted_ids[2].0];
    let least_common_product = least_common_ids[0] * least_common_ids[1] * least_common_ids[2];
    println!("3 least common IDs: {:?}", least_common_ids);
    println!("Product: {}", least_common_product); // 136550880
}

// Sorted in ascending order of occurrence
fn get_sorted_ids_by_occurrence(ids: &Vec<u32>) -> Vec<(u32, u32)> {
    let mut ids_map: HashMap<u32, u32> = HashMap::new();

    // Count times each key comes
    for id in ids {
        match ids_map.get(id) {
            Some(&seen) => {
                *ids_map.get_mut(id).unwrap() = seen + 1;
            }
            None => {
                ids_map.insert(*id, 1);
            }
        }
    }

    // Sort a vec of IDs by value: occurrences
    let mut sorted_ids: Vec<(u32, u32)> = ids_map.iter().map(|val| (*val.0, *val.1)).collect();
    sorted_ids.sort_by(|a, b| a.1.cmp(&b.1));

    sorted_ids
}
