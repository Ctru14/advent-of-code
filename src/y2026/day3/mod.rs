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

    // Part 2: Allow for square rotations and count
    let rotated_squares = count_squares_rotated(&map);
    // 849 is too low
    println!(
        "The map has {} squares of trees with rotation",
        rotated_squares
    );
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

fn count_squares_rotated(map: &Vec<Vec<char>>) -> usize {
    let width: usize = map[0].len();
    let height: usize = map.len();
    let mut count: usize = 0;

    // Loop through each point and look for squares formed from any point to
    // the (upper-right] of it. For example, with *'s:
    //
    // x**
    // #**
    // xxx
    for x in 0..width - 1 {
        for y in 0..height - 1 {
            // Start (x, y) and look for all points to the right, same row and up
            if map[y][x] == '#' {
                for tx in x + 1..width {
                    for ty in 0..y + 1 {
                        if map[ty][tx] == '#' {
                            let dy = y - ty;
                            let dx = tx - x;
                            if map
                                .get(y + dx)
                                .is_some_and(|row| row.get(x + dy) == Some(&'#'))
                                && map
                                    .get(y - dy + dx)
                                    .is_some_and(|row| row.get(x + dx + dy) == Some(&'#'))
                            {
                                count += 1;
                            }
                        }
                    }
                }
                /*
                dy=3 dx=1   ty tx
                .#...       [0][1]
                ....#                [1][4]
                .....   y  x
                #....  [3][0]
                ...#.            [4][3]
                */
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
    use crate::y2026::day3::{convert_to_map, count_squares, count_squares_rotated};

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

    const P2TEST1: &str = "#...#\n.....\n.....\n.....\n#...#"; // 1
    const P2TEST2: &str = ".#...\n....#\n.....\n#....\n...#."; // 1
    const P2TEST3: &str = "..#..\n.....\n#...#\n.....\n..#.."; // 1
    const P2TEST4: &str = "....#..\n.......\n#......\n.......\n......#\n.......\n..#...."; // 1
    const P2TEST5: &str = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"; // 6
    const P2TEST6: &str = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."; // 6
    const P2TEST7: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#"; // 5
    const P2TEST8: &str = "#######\n#######\n#######\n#######\n#######\n#######\n#######"; // 196

    #[test]
    fn test_part2() {
        let cases = [
            P2TEST1, P2TEST2, P2TEST3, P2TEST4, P2TEST5, P2TEST6, P2TEST7, P2TEST8,
        ];

        let answers: [usize; 8] = [1, 1, 1, 1, 6, 6, 5, 196];
        for (&test, &ans) in cases.iter().zip(answers.iter()) {
            let map = convert_to_map(test);
            let count = count_squares_rotated(&map);
            println!("Map:\n{}\nCount: {}\nExpected: {}\n\n", test, count, ans);
            assert_eq!(count, ans)
        }
    }
}
