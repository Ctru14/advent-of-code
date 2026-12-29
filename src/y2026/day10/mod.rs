pub(crate) fn solve_day10() {
    // Get input: Maps of robots
    // let input = include_str!("day10-input.txt");
    let input = include_str!("day10-test.txt");

    let regions: Vec<Vec<Vec<char>>> = get_regions(input);

    let mut maps: Vec<Vec<Vec<Tile>>> = Vec::new();
    let mut distances: Vec<Vec<usize>> = Vec::new();
    for region in regions {
        let mut map = parse_region(&region);
        fill_commands(&mut map);
        distances.push(find_distances(&map, &region));
        maps.push(map);
    }

    println!("Distances: {:?}", distances);

    // Part 1: Multiply the sum of all the distances
    let distance_product = calculate_instruction_product(&distances);
    println!("Product of distances: {}", distance_product); // 41269702656
}

fn calculate_instruction_product(distances: &Vec<Vec<usize>>) -> usize {
    let mut product = 1;

    for dists in distances {
        let mut sum = 0;
        for d in dists {
            sum += d;
        }
        product *= sum;
    }

    product
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Directions {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
enum Tile {
    Wall,
    Open,
    Finish,
    /// Stack of commands needed to get to the finish
    /// \[0] is the last direction to finish, \[len-1] is the immediate step to take
    Commands(Vec<Directions>),
}

/// One region at a time. Turns a starting region into an enum map for distance tracking
fn parse_region(region: &Vec<Vec<char>>) -> Vec<Vec<Tile>> {
    let mut map: Vec<Vec<Tile>> = Vec::with_capacity(region.len());
    for line in region {
        let mut row = Vec::with_capacity(line.len());
        for c in line {
            match c {
                '#' => {
                    row.push(Tile::Wall);
                }
                '@' => {
                    row.push(Tile::Open);
                }
                '.' => {
                    row.push(Tile::Open);
                }
                'S' => {
                    row.push(Tile::Finish);
                }
                _ => {
                    panic!("Unexpected map character: {}", c);
                }
            }
        }

        map.push(row);
    }

    map
}

fn fill_commands(map: &mut Vec<Vec<Tile>>) {
    let mut steps: Vec<(usize, usize)> = Vec::new();
    // _print_region(region);
    let rows = map.len();
    let cols = map[0].len();

    // Starting condition: S safe squares (all on second to last line)
    for c in 1..cols {
        if map[rows - 2][c] == Tile::Finish {
            // Check sides - actually only left and up for the final spot
            if map[rows - 2][c - 1] == Tile::Open {
                steps.push((rows - 2, c - 1));
                map[rows - 2][c - 1] = Tile::Commands(vec![Directions::Right]);
            }
            if map[rows - 3][c] == Tile::Open {
                steps.push((rows - 3, c));
                map[rows - 3][c] = Tile::Commands(vec![Directions::Down]);
            }
        }
    }

    let dirs = [
        Directions::Down,
        Directions::Up,
        Directions::Left,
        Directions::Right,
    ];

    while !steps.is_empty() {
        let mut next_steps: Vec<(usize, usize)> = Vec::new();
        for (r, c) in steps {
            let coords = [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)];
            // Check all directions
            for (&dir, (row, col)) in dirs.iter().zip(coords) {
                if map[row][col] == Tile::Open {
                    next_steps.push((row, col));
                    map[row][col] = map[r][c].clone();
                    if let Tile::Commands(vec) = &mut map[row][col] {
                        vec.push(dir);
                    } else {
                        panic!("Unexpected direction! {:?} at ({}, {})", dir, row, col);
                    }
                }
            }
        }
        steps = next_steps;
    }
}

fn find_distances(map: &Vec<Vec<Tile>>, region: &Vec<Vec<char>>) -> Vec<usize> {
    let mut distances = Vec::new();

    // Find length of commands on the starting tile on the second row
    for (tile, &ch) in map[1].iter().zip(region[1].iter()) {
        if ch == '@' {
            if let Tile::Commands(commands) = tile {
                distances.push(commands.len());
            } else {
                panic!("Unexpected tile at robot start: {:?}", tile);
            }
        }
    }

    distances
}

// Yield a list of all the individual robot grids from the input string
fn get_regions(input: &str) -> Vec<Vec<Vec<char>>> {
    let mut regions = Vec::new();

    let mut current: Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        if line.is_empty() {
            regions.push(current);
            current = Vec::new();
        } else {
            current.push(line.chars().collect());
        }
    }
    if !current.is_empty() {
        regions.push(current);
    }

    regions
}

fn _print_region(region: &Vec<Vec<char>>) {
    for row in region {
        for c in row {
            print!("{}", c);
        }
        println!("");
    }
}
