use std::cmp::min;

pub(crate) fn solve_day3() {
    // Get input: 2d map of the forest
    let input = include_str!("day3-input.txt").trim();

    // Transform str input into 2d chars vec
    // # = tree, . = nothing
    let map: Vec<Vec<char>> = convert_to_map(input);

    // Part 1: See how many squares of trees there are
    let squares = count_squares(&map);
    println!("The map has {} squares of trees", squares);
}

fn count_squares(map: &Vec<Vec<char>>) -> usize {
    let width: usize = map[0].len();
    let height: usize = map.len();
    let mut count: usize = 0;

    // Loop through the map and count number of square arrangements
    // starting with each tree as the top-left
    for x in 0..width - 1 {
        for y in 0..height - 1 {
            // Start (x, y) as the top-left
            if map[y][x] == '#' {
                // Check all patterns that fit in the grid
                for size in 1..min(width - x, height - y) {
                    match (map[y + size][x], map[y][x + size], map[y + size][x + size]) {
                        ('#', '#', '#') => count += 1,
                        _ => {}
                    }
                }
            }
        }
    }

    count
}

fn convert_to_map(input: &str) -> Vec<Vec<char>> {
    let str_vec: Vec<&str> = input.split("\n").collect();
    str_vec.iter().map(|&s| s.chars().collect()).collect()
}

#[cfg(test)]
mod tests {
    use crate::y2026::day3::{convert_to_map, count_squares};

    const P1TEST1: &str = "#...#\n.....\n.....\n.....\n#...#"; // 1
    const P1TEST2: &str = ".#..#\n.....\n.....\n.#..#\n....."; // 1
    const P1TEST3: &str = ".....\n.....\n.##..\n.##..\n....."; // 1
    const P1TEST4: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#"; // 1
    const P1TEST5: &str = "#..#\n.##.\n.##.\n#..#"; // 2
    const P1TEST6: &str = "#...#\n.....\n..#.#\n.....\n#.#.#"; // 2
    const P1TEST7: &str = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"; // 2
    const P1TEST8: &str = ".##..\n.##.#\n.....\n#.##.\n..##."; // 2
    const P1TEST9: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#"; // 5
    const P1TESTA: &str = "#####\n#####\n#####\n#####\n#####"; // 30

    #[test]
    fn test_part1() {
        let cases = [
            P1TEST1, P1TEST2, P1TEST3, P1TEST4, P1TEST5, P1TEST6, P1TEST7, P1TEST8, P1TEST9,
            P1TESTA,
        ];
        let answers: [usize; 10] = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        for (&test, &ans) in cases.iter().zip(answers.iter()) {
            let map = convert_to_map(test);
            assert_eq!(count_squares(&map), ans)
        }
    }
}
