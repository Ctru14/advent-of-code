// This waypoint pattern repeats on the ground
// const WAYPOINTS: &str = "roygbv";
const NUM_WPS: usize = 6;

pub(crate) fn solve_day2() {
    // Get input: instructions for the Robot to travel
    let input = include_str!("day2-input.txt").trim();

    // Part 1: Total sitance traveled from these instructions
    let dist = run_robot_program(input);
    println!("Total distance traveled: {} spaces", dist);

    // Part 2: Rearrange the program for the largest distance
    let longest_insts = rearrange_for_longest_distance(input);
    let longest_dist = run_robot_program(&longest_insts);
    println!(
        "Longest distance traveled rearranged: {} spaces",
        longest_dist
    );
}

// Run the robot program and returns the total distance traveled
fn run_robot_program(insts: &str) -> usize {
    let mut dist: usize = 0;
    let mut pos = 'r';

    for next in insts.chars() {
        dist += dist_to_next_waypoint(pos, next);
        pos = next;
    }

    dist
}

fn rearrange_for_longest_distance(insts: &str) -> String {
    // The longest distance is to always jump to the color you're on,
    // then go to the next one from the end
    // The matched indices can be used for sorting
    let mut chars: Vec<char> = insts.chars().collect();
    chars.sort_by(|&a, &b| waypoint_to_index(b).cmp(&waypoint_to_index(a)));
    chars.into_iter().collect()
}

// Get the distance to the next waypoint given the current one
fn dist_to_next_waypoint(cur: char, next: char) -> usize {
    let cur_idx = waypoint_to_index(cur);
    let next_idx = waypoint_to_index(next);

    let wp = match (next_idx + NUM_WPS - cur_idx) % NUM_WPS {
        0 => NUM_WPS,
        i => i,
    };

    println!("Moving from {} to {}: {} spaces", cur, next, wp);

    wp
}

// Always returns 1 - 6
fn waypoint_to_index(wp: char) -> usize {
    match wp {
        'r' => 6, // 6 instead of 0 so the P2 distance sorting works. In P1 mod cancels it out
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("{} is not a waypoint!", wp),
    }
}

#[cfg(test)]
mod tests {
    use crate::y2026::day2::{rearrange_for_longest_distance, run_robot_program};

    #[test]
    fn test_part1() {
        let test1 = "roygbv";
        let test2 = "vbgyor";
        let test3 = "vvvvvv";

        assert_eq!(run_robot_program(test1), 11);
        assert_eq!(run_robot_program(test2), 30);
        assert_eq!(run_robot_program(test3), 35);
    }

    #[test]
    fn test_part2() {
        let test1 = "rybryb";
        let test2 = "vrvbvg";
        let test3 = "groovyyoyo";
        let test4 = "roygbvroygbvroygbv";

        let longest_1 = rearrange_for_longest_distance(test1);
        let longest_2 = rearrange_for_longest_distance(test2);
        let longest_3 = rearrange_for_longest_distance(test3);
        let longest_4 = rearrange_for_longest_distance(test4);

        assert_eq!(&longest_1, "rrbbyy");
        assert_eq!(&longest_2, "rvvvbg");

        assert_eq!(run_robot_program(&longest_1), 32);
        assert_eq!(run_robot_program(&longest_2), 33);
        assert_eq!(run_robot_program(&longest_3), 55);
        assert_eq!(run_robot_program(&longest_4), 103);
    }
}
