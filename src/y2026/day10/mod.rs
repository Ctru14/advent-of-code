use std::cmp::Reverse;
use std::sync::{Arc, Mutex};
use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::Display,
    thread,
};

pub(crate) fn solve_day10() {
    // Get input: Maps of robots
    let (input, test) = (include_str!("day10-input.txt"), false);
    // let (input, test) = (include_str!("day10-test.txt"), true);

    let regions: Vec<Vec<Vec<char>>> = get_regions(input);

    let mut maps: Vec<Vec<Vec<Tile>>> = Vec::new();
    let mut distances: Vec<Vec<usize>> = Vec::new();
    for region in &regions {
        let mut map = parse_region(&region);
        fill_commands(&mut map);
        distances.push(find_distances(&map, &region));
        maps.push(map);
    }

    println!("Distances: {:?}", distances);

    // Part 1: Multiply the sum of all the distances
    let distance_product = calculate_instruction_product(&distances);
    println!("Product of distances: {}", distance_product); // 41269702656

    // Part 2: Broadcast mode
    // All robots receive the same directions - find the smallest commands to get all to finish
    let broadcast_product = Arc::new(Mutex::new(1));
    let mut handles = Vec::new();

    for (n, (region_ref, map_ref)) in regions.iter().zip(maps.iter()).enumerate() {
        let region = region_ref.clone();
        let map = map_ref.clone();
        let broadcast_product = Arc::clone(&broadcast_product);
        let handle = thread::spawn(move || {
            let broadcast_dist = broadcast_distance(n, &map, &region, test);
            let mut product = broadcast_product.lock().unwrap();
            *product *= broadcast_dist;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Product: {}", *(broadcast_product.lock().unwrap())); // 965580000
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Direction::Up => write!(f, "U"),
            Direction::Down => write!(f, "D"),
            Direction::Left => write!(f, "L"),
            Direction::Right => write!(f, "R"),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
enum Tile {
    Wall,
    Open,
    Finish,
    /// Stack of commands needed to get to the finish
    /// \[0] is the last direction to finish, \[len-1] is the immediate step to take
    Commands(Vec<Direction>),
}

fn broadcast_distance(
    n: usize,
    map: &Vec<Vec<Tile>>,
    region: &Vec<Vec<char>>,
    test: bool,
) -> usize {
    let mut commands: Vec<Direction> = Vec::new();
    let mut visited: HashMap<u128, usize> = HashMap::new();

    // Fill in starting robot positions
    let mut positions: Vec<(usize, usize)> = Vec::new();
    for (c, &square) in region[1].iter().enumerate() {
        if square == '@' {
            positions.push((1, c));
        }
    }

    // Search the space for getting all robots to the safe zone!
    let astar_ans = search_directions_astar(n, &positions, map);
    println!(
        "[{}] Answer found from A* method: {} commands",
        n, astar_ans
    );
    if !test {
        return astar_ans;
    }

    let bfs_ans = search_directions_bfs(n, &positions, map);
    println!("[{}] Answer found from BFS method: {} commands", n, bfs_ans);

    let mut dfs_ans: usize = usize::MAX;
    search_directions_dfs(
        n,
        &positions,
        map,
        &mut commands,
        &mut visited,
        &mut dfs_ans,
    );
    println!("[{}] Answer found from DFS method: {} commands", n, dfs_ans);

    if astar_ans != bfs_ans || bfs_ans != dfs_ans {
        panic!(
            "Answers don't match! A*: {} BFS: {} DFS: {}",
            astar_ans, bfs_ans, dfs_ans
        );
    }

    dfs_ans
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchEntry {
    dist: usize,
    commands: Vec<Direction>,
    positions: Vec<(usize, usize)>,
}

impl PartialOrd for SearchEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some((self.dist + self.commands.len()).cmp(&(other.dist + other.commands.len())))
    }
}

impl Ord for SearchEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.dist + self.commands.len()).cmp(&(other.dist + other.commands.len()))
    }
}

fn search_directions_astar(
    n: usize,
    positions: &Vec<(usize, usize)>,
    map: &Vec<Vec<Tile>>,
) -> usize {
    let mut visited: HashSet<u128> = HashSet::new();
    let mut to_search: BinaryHeap<Reverse<SearchEntry>> = BinaryHeap::new();
    to_search.push(Reverse(SearchEntry {
        dist: max_robot_dist_from_goal(positions, map),
        commands: Vec::new(),
        positions: positions.clone(),
    }));
    while !to_search.is_empty() {
        let entry = to_search.pop().unwrap().0;
        if all_robots_safe(&entry.positions, map) {
            print!(
                "[{}] Final entry found! Length {} - ",
                n,
                entry.commands.len()
            );
            _print_commands(&entry.commands);
            return entry.commands.len();
        }

        for (dir, _score) in evaluate_directions(&entry.positions, map) {
            if let Some(new_positions) = new_robot_positions(&entry.positions, dir, map) {
                if visited.insert(visited_key(&new_positions, map)) {
                    let new_dist = max_robot_dist_from_goal(positions, map);
                    if new_dist <= entry.dist {
                        let mut new_commands = entry.commands.clone();
                        new_commands.push(dir);
                        to_search.push(Reverse(SearchEntry {
                            dist: max_robot_dist_from_goal(positions, map),
                            commands: new_commands,
                            positions: new_positions,
                        }));
                    }
                }
            }
        }
    }
    panic!("No safe location found!");
}

fn max_robot_dist_from_goal(positions: &Vec<(usize, usize)>, map: &Vec<Vec<Tile>>) -> usize {
    let mut max = 0;
    for (r, c) in positions {
        if let Tile::Commands(commands) = &map[*r][*c] {
            max = max.max(commands.len());
        }
    }
    max
}

fn search_directions_bfs(
    _n: usize,
    positions: &Vec<(usize, usize)>,
    map: &Vec<Vec<Tile>>,
) -> usize {
    let mut visited: HashSet<Vec<(usize, usize)>> = HashSet::new();
    let mut to_search: Vec<Vec<(usize, usize)>> = vec![positions.clone()];
    let mut count = 1;
    while !to_search.is_empty() {
        let mut next = Vec::with_capacity(3 * to_search.len());
        for pos_list in to_search {
            for (dir, _score) in evaluate_directions(&pos_list, map) {
                if let Some(new_positions) = new_robot_positions(&pos_list, dir, map) {
                    if visited.insert(new_positions.clone()) {
                        if all_robots_safe(&new_positions, map) {
                            // println!("")
                            return count;
                        }
                        next.push(new_positions);
                    }
                }
            }
        }
        to_search = next;
        count += 1;
    }
    panic!("No safe location found!");
}

fn search_directions_dfs(
    n: usize,
    positions: &Vec<(usize, usize)>,
    map: &Vec<Vec<Tile>>,
    commands: &mut Vec<Direction>,
    visited: &mut HashMap<u128, usize>,
    minimum: &mut usize,
) {
    if all_robots_safe(positions, map) {
        let len = commands.len();
        if len <= *minimum {
            print!("[{}] Found new minimum! {} - ", n, len);
            _print_commands(commands);
            *minimum = len;
        }
        return;
    }

    if commands.len() > *minimum {
        // println!("Skipping this branch since it's larger ({}) than our minimum found ({})", commands.len(), minimum);
        return;
    }

    for (dir, _score) in evaluate_directions(positions, map) {
        // if score < i32::MAX {
        let test_new_positions = new_robot_positions(positions, dir, map);
        if let Some(new_positions) = test_new_positions {
            if !visited.contains_key(&visited_key(&new_positions, map))
                || *visited.get(&visited_key(&new_positions, map)).unwrap() > commands.len()
            {
                visited.insert(visited_key(&new_positions, map), commands.len());
                // println!("Testing moving {:?} to positions {:?}", dir, positions);
                commands.push(dir);
                // Continue searching
                search_directions_dfs(n, &new_positions, map, commands, visited, minimum);
                // Undo for next branch
                _ = commands.pop();
            } else {
                // print!("{}: Skipping moving {:?} with visited status {:?} - ", commands.len(), dir, visited.get(positions));
                // _print_commands(commands);
            }
        } else {
            // print!("{}: Skipping moving {:?} since no robot moves - ", commands.len(), dir);
            // _print_commands(commands);
        }
        // } else {
        // print!("{}: Skipping moving {:?} since no robot gets closer - ", commands.len(), dir);
        // _print_commands(commands);
        // }
    }
}

fn visited_key(positions: &Vec<(usize, usize)>, map: &Vec<Vec<Tile>>) -> u128 {
    let rows = map.len() - 2;
    let cols = map[0].len() - 2;
    let row_bits = rows.bit_width();
    let col_bits = cols.bit_width();
    let mut out = 0;
    for (n, (r, c)) in positions.iter().enumerate() {
        out |= ((((*c - 1) as u128) << row_bits) | ((*r - 1) as u128))
            << (n * (row_bits + col_bits) as usize);
    }
    out
}

fn evaluate_directions(
    positions: &Vec<(usize, usize)>,
    map: &Vec<Vec<Tile>>,
) -> [(Direction, i32); 4] {
    let mut options: [(Direction, i32); 4] = [
        (Direction::Up, i32::MAX),
        (Direction::Down, i32::MAX),
        (Direction::Left, i32::MAX),
        (Direction::Right, i32::MAX),
    ];
    for (dir, score) in &mut options {
        *score = score_direction(positions, map, *dir);
    }
    options.sort_by(|a, b| a.1.cmp(&b.1));
    // println!(
    //     "\nFrom positions: {:?}\nOptions are: {:?}\nChoose: {:?}",
    //     positions, options, options[0]
    // );
    options
}

fn score_direction(positions: &Vec<(usize, usize)>, map: &Vec<Vec<Tile>>, dir: Direction) -> i32 {
    // What would the change in remaining commands be if we went with this direction?
    let mut current = 0;
    let mut total = 0;
    let mut some_move_closer = false;
    for (r, c) in positions {
        // Track current commands left
        let remaining = match &map[*r][*c] {
            Tile::Commands(commands) => commands.len(),
            Tile::Finish => 0,
            _ => {
                panic!("The robot should not be on this square!")
            }
        };
        current += remaining as i32;
        let (r_test, c_test) = match dir {
            Direction::Up => (r - 1, *c),
            Direction::Down => (r + 1, *c),
            Direction::Left => (*r, c - 1),
            Direction::Right => (*r, c + 1),
        };
        let test_remaining = match &map[r_test][c_test] {
            Tile::Open => {
                panic!("No tiles should be open!")
            }
            Tile::Wall => remaining,
            Tile::Finish => 0,
            Tile::Commands(commands) => commands.len(),
        };
        if test_remaining < remaining {
            some_move_closer = true;
        }
        total += test_remaining as i32;
    }

    if some_move_closer {
        total - current
    } else {
        i32::MAX
    }
}

fn all_robots_safe(positions: &Vec<(usize, usize)>, map: &Vec<Vec<Tile>>) -> bool {
    for (r, c) in positions {
        if map[*r][*c] != Tile::Finish {
            return false;
        }
    }
    true
}

// Returns None if none of the robots can make this move
fn new_robot_positions(
    positions: &Vec<(usize, usize)>,
    dir: Direction,
    map: &Vec<Vec<Tile>>,
) -> Option<Vec<(usize, usize)>> {
    let mut new_positions = Vec::new();
    for (r, c) in positions {
        let (new_r, new_c) = match dir {
            Direction::Up => (*r - 1, *c),
            Direction::Down => (*r + 1, *c),
            Direction::Left => (*r, *c - 1),
            Direction::Right => (*r, *c + 1),
        };

        // Only move to valid tiles
        if map[new_r][new_c] != Tile::Wall && map[new_r][new_c] != Tile::Open {
            new_positions.push((new_r, new_c));
        } else {
            new_positions.push((*r, *c));
        }
    }

    if new_positions == *positions {
        None
    } else {
        Some(new_positions)
    }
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
                map[rows - 2][c - 1] = Tile::Commands(vec![Direction::Right]);
            }
            if map[rows - 3][c] == Tile::Open {
                steps.push((rows - 3, c));
                map[rows - 3][c] = Tile::Commands(vec![Direction::Down]);
            }
        }
    }

    let dirs = [
        Direction::Down,
        Direction::Up,
        Direction::Left,
        Direction::Right,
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
fn _print_commands(commands: &Vec<Direction>) {
    for dir in commands {
        print!("{}", dir);
    }
    println!("");
}
