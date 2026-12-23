use chrono::{DateTime, Local, TimeDelta};

pub(crate) fn solve_day9() {
    let input = include_str!("day9-input.txt");
    let input_test1 = include_str!("day9-test.txt");
    let input_test2 = include_str!("day9-test2.txt");

    let mut pcb: Vec<Vec<char>> = pcb_from(input);
    let mut pcb_test1: Vec<Vec<char>> = pcb_from(input_test1);
    let mut pcb_test2: Vec<Vec<char>> = pcb_from(input_test2);

    // Fill PCB with everything we can deduce
    fill_pcb(&mut pcb);
    fill_pcb(&mut pcb_test1);
    fill_pcb(&mut pcb_test2);

    let print_time = calculate_pcb_print_time(&pcb);

    // Part 1: Print time of the PCB
    println!(
        "Print time of the {}x{} PCB: {} microseconds",
        pcb.len(),
        pcb[0].len(),
        print_time
    ); // 7959231106

    _print_pcb(&pcb);

    // Part 2: Actually, the PCB traces form a closed loop
    // Find print time for a closed loop PCB

    println!("\nPart 2: Close the loop");
    fill_pcb_loop(&mut pcb);

    // Test 1 only since this is slow and I want to get rid of the unused warnings easily without deleting
    close_pcb_loop_by_grid(&mut pcb_test1);

    if close_pcb_loop_with_dfs(&mut pcb_test2) != DfsStatus::Success {
        println!("Uh oh, the loop didn't close...");
    }

    // Test 1: 662985
    // Test 2: 2663193
    // Input: 8791130001
    let closed_print_time = calculate_pcb_print_time(&pcb);

    _print_pcb(&pcb);

    println!(
        "Print time with the closed loop: {} microseconds",
        closed_print_time
    );
}

const CONNECTS_UP: [char; 3] = ['|', 'L', 'J'];
const CONNECTS_DOWN: [char; 3] = ['|', 'F', '7'];
const CONNECTS_LEFT: [char; 3] = ['-', '7', 'J'];
const CONNECTS_RIGHT: [char; 3] = ['-', 'F', 'L'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn get_connecting_square(dir1: Direction, dir2: Direction) -> char {
    match (dir1, dir2) {
        (Direction::Up, Direction::Down) => '|',
        (Direction::Down, Direction::Up) => '|',
        (Direction::Up, Direction::Left) => 'J',
        (Direction::Left, Direction::Up) => 'J',
        (Direction::Up, Direction::Right) => 'L',
        (Direction::Right, Direction::Up) => 'L',
        (Direction::Down, Direction::Left) => '7',
        (Direction::Left, Direction::Down) => '7',
        (Direction::Down, Direction::Right) => 'F',
        (Direction::Right, Direction::Down) => 'F',
        (Direction::Left, Direction::Right) => '-',
        (Direction::Right, Direction::Left) => '-',
        _ => {
            panic!("Can't get connecting square for two of the same directions!");
        }
    }
}

fn get_direction(from: Direction, square: char) -> Option<Direction> {
    match (from, square) {
        (Direction::Down, '|') => Some(Direction::Up),
        (Direction::Up, '|') => Some(Direction::Down),
        (Direction::Up, 'J') => Some(Direction::Left),
        (Direction::Left, 'J') => Some(Direction::Up),
        (Direction::Right, 'L') => Some(Direction::Up),
        (Direction::Up, 'L') => Some(Direction::Right),
        (Direction::Down, '7') => Some(Direction::Left),
        (Direction::Left, '7') => Some(Direction::Down),
        (Direction::Down, 'F') => Some(Direction::Right),
        (Direction::Right, 'F') => Some(Direction::Down),
        (Direction::Right, '-') => Some(Direction::Left),
        (Direction::Left, '-') => Some(Direction::Right),
        _ => {
            // println!("Can't get direction for square {} from {:?}", square, from);
            None
        }
    }
}

fn close_pcb_loop_by_grid(pcb: &mut Vec<Vec<char>>) {
    let rows = pcb.len();
    let cols = pcb[0].len();

    let mut count: usize = 0;
    for r in 0..rows {
        for c in 0..cols {
            if pcb[r][c] == '.' {
                count += 1;
            }
        }
    }
    let mut record = count;

    if !add_pcb_and_check_loop(pcb, 0, 0, count, &mut record) {
        println!("Darn");
    }
}

fn add_pcb_and_check_loop(
    pcb: &mut Vec<Vec<char>>,
    r: usize,
    c: usize,
    remaining: usize,
    record: &mut usize,
) -> bool {
    if remaining == 0 {
        return check_full_loop(pcb);
    } else if small_loop_from(pcb, r, c) {
        // println!("Loop found at [{}][{}]", r, c);
        return false;
    }

    // if remaining < *record {
    //     println!("[{}] {} remaining!", chrono::Local::now(), record);
    //     *record = remaining;
    // }

    // Get the next open square
    let (r_next, c_next) = find_next_open(pcb, r, c).unwrap();

    // println!("\n[{}][{}]: Checking to [{}][{}]. {} remaining.", r, c, r_next, c_next, remaining);
    // _print_pcb_indices(pcb);

    // Check if it can be deduced
    if let Some(square) = try_deduce_square(pcb, r_next, c_next) {
        pcb[r_next][c_next] = square;
        // println!("[{}][{}]: Deduced [{}][{}] to be {}", r, c, r_next,  c_next, square);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            // println!("[{}][{}]: Deduced PCB returned true!", r, c);
            return true;
        } else {
            // println!("[{}][{}]: Deduced {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
            return false;
        }
    }

    // Try all possible directions
    let can_lrud: (bool, bool, bool, bool) = (
        can_go_left(pcb, r_next, c_next),
        can_go_right(pcb, r_next, c_next),
        can_go_up(pcb, r_next, c_next),
        can_go_down(pcb, r_next, c_next),
    );

    if let (true, true, _, _) = can_lrud {
        pcb[r_next][c_next] = '-'; // L-R
        // println!("[{}][{}]: Testing [{}][{}] as {}", r, c, r_next, c_next, pcb[r_next][c_next]);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            return true;
        } else {
            // println!("[{}][{}]: Tested {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
        }
    }
    if let (true, _, true, _) = can_lrud {
        pcb[r_next][c_next] = 'J'; // L-U
        // println!("[{}][{}]: Testing [{}][{}] as {}", r, c, r_next, c_next, pcb[r_next][c_next]);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            return true;
        } else {
            // println!("[{}][{}]: Tested {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
        }
    }
    if let (true, _, _, true) = can_lrud {
        pcb[r_next][c_next] = '7'; // L-D
        // println!("[{}][{}]: Testing [{}][{}] as {}", r, c, r_next, c_next, pcb[r_next][c_next]);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            return true;
        } else {
            // println!("[{}][{}]: Tested {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
        }
    }
    if let (_, true, true, _) = can_lrud {
        pcb[r_next][c_next] = 'L'; // R-U
        // println!("[{}][{}]: Testing [{}][{}] as {}", r, c, r_next, c_next, pcb[r_next][c_next]);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            return true;
        } else {
            // println!("[{}][{}]: Tested {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
        }
    }
    if let (_, true, _, true) = can_lrud {
        pcb[r_next][c_next] = 'F'; // R-D
        // println!("[{}][{}]: Testing [{}][{}] as {}", r, c, r_next, c_next, pcb[r_next][c_next]);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            return true;
        } else {
            // println!("[{}][{}]: Tested {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
        }
    }
    if let (_, _, true, true) = can_lrud {
        pcb[r_next][c_next] = '|'; // U-D
        // println!("[{}][{}]: Testing [{}][{}] as {}", r, c, r_next, c_next, pcb[r_next][c_next]);
        if add_pcb_and_check_loop(pcb, r_next, c_next, remaining - 1, record) {
            return true;
        } else {
            // println!("[{}][{}]: Tested {} did not work at [{}][{}], undoing...", r, c, pcb[r_next][c_next], r_next,  c_next);
            pcb[r_next][c_next] = '.';
        }
    }

    // println!("[{}][{}]: No valid directions found for [{}][{}], resetting...", r, c, r_next, c_next);
    false
}

// Finds the next '.' square, not including [r][c]
fn find_next_open(pcb: &Vec<Vec<char>>, r_cur: usize, c_cur: usize) -> Option<(usize, usize)> {
    let rows = pcb.len();
    let cols = pcb[0].len();
    let mut r = r_cur;
    let mut c = c_cur;

    c += 1; // Check next one
    while r < rows {
        while c < cols {
            if pcb[r][c] == '.' {
                return Some((r, c));
            }
            c += 1;
        }
        c = 0;
        r += 1;
    }

    None
}

// Do a DFS on all the possible routes until a closed loop is found
fn close_pcb_loop_with_dfs(pcb: &mut Vec<Vec<char>>) -> DfsStatus {
    let rows = pcb.len();
    let cols = pcb[0].len();

    // Setup: find most top-left open space and count number of open spaces
    let mut r_start: usize = 0; // [0][0] is always F
    let mut c_start: usize = 0;
    let mut count: usize = 0;
    for r in 0..rows {
        for c in 0..cols {
            if pcb[r][c] == '.' {
                count += 1;
                if r_start == 0 && c_start == 0 {
                    r_start = r;
                    c_start = c;
                }
            }
        }
    }

    // Create visited grid
    let mut visited: Vec<Vec<bool>> = Vec::with_capacity(rows);
    for _ in 0..rows {
        let mut row = Vec::with_capacity(cols);
        for _ in 0..cols {
            row.push(false);
        }
        visited.push(row);
    }
    let mut visited_check = visited.clone();

    let mut check: Vec<Vec<ConnectionCheck>> = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut row = Vec::with_capacity(cols);
        for c in 0..cols {
            if visited[r][c] {
                row.push(ConnectionCheck::Visited);
            } else if pcb[r][c] == '#' {
                row.push(ConnectionCheck::Blocked);
            } else {
                row.push(ConnectionCheck::Unknown);
            }
        }
        check.push(row);
    }

    // Find the connected direction of the starting point - guaranteed to be exactly one for the initial point
    let from = connected_from(pcb, r_start, c_start).unwrap();

    let mut context = Context {
        dfs_count: 0,
        remaining_record: count,
        loops_checked: 0,
        check,
        check_queue: Vec::new(),
        last_status: DfsStatus::Unknown,
        last_print_time: chrono::Local::now() - TimeDelta::minutes(9),
    };

    // Start the DFS
    // println!(
    //     "Starting DFS search: from {:?} searching square [{}][{}]",
    //     from, r_start, c_start
    // );
    let status = close_loop_dfs(
        pcb,
        r_start,
        c_start,
        from,
        count,
        &mut visited,
        &mut visited_check,
        &mut context,
    );

    // println!("DFS called {} times. Checked {} full loops", context.dfs_count, context.loops_checked);

    status
}

struct Context {
    dfs_count: usize,
    remaining_record: usize,
    loops_checked: usize,
    check: Vec<Vec<ConnectionCheck>>,
    check_queue: Vec<(usize, usize)>,
    last_status: DfsStatus,
    last_print_time: DateTime<Local>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum DfsStatus {
    Success,
    BlockedOff,
    SmallLoops,
    FullNoLoop,
    NoneFound,
    Visited,
    Unknown,
}

// Returns if it's possible
// r,c = the current point to examine and try
fn close_loop_dfs(
    pcb: &mut Vec<Vec<char>>,
    r: usize,
    c: usize,
    from: Direction,
    remaining: usize,
    visited: &mut Vec<Vec<bool>>,
    visited_check: &mut Vec<Vec<bool>>,
    context: &mut Context,
) -> DfsStatus {
    context.dfs_count += 1;
    let directions = [
        Direction::Left,
        Direction::Up,
        Direction::Down,
        Direction::Right,
    ];
    // _print_pcb_indices(pcb, visited);
    // println!("");

    if visited[r][c] {
        context.last_status = DfsStatus::Visited;
        return DfsStatus::Visited;
    }

    let now = chrono::Local::now();
    if now - context.last_print_time > TimeDelta::minutes(10) {
        // println!("[{}] Ping - {} DFS times called. Checking [{}][{}], {} remaining. Last status = {:?}", now, context.dfs_count, r, c, remaining, context.last_status);
        context.last_print_time = now;
    }

    if remaining < context.remaining_record {
        // println!("");
        // _print_pcb_visited(pcb, visited);
        // println!("[{}] New lowest remaining: {}, checking [{}][{}]. Last status = {:?}", chrono::Local::now(), remaining, r, c, context.last_status);
        context.remaining_record = remaining;
    }

    visited[r][c] = true;

    if context.last_status == DfsStatus::BlockedOff || context.dfs_count % 512 == 0 {
        if are_there_any_blocked_off_areas(
            pcb,
            visited,
            &mut context.check,
            &mut context.check_queue,
        ) {
            context.last_status = DfsStatus::BlockedOff;
            return DfsStatus::BlockedOff;
        }
    }
    if context.last_status == DfsStatus::SmallLoops || context.dfs_count % 512 == 0 {
        if are_there_any_smaller_loops(pcb) {
            context.last_status = DfsStatus::SmallLoops;
            return DfsStatus::SmallLoops;
        }
    }

    if remaining == 0 {
        let num_digits_loops_checked = context.loops_checked.to_string().len();
        context.loops_checked += 1;
        let num_digits_loops_checked_now = context.loops_checked.to_string().len();
        if num_digits_loops_checked != num_digits_loops_checked_now {
            println!(
                "\n[{}] Checking full loop # {}",
                chrono::Local::now(),
                num_digits_loops_checked_now
            );
        }
        if check_full_loop(pcb) {
            context.last_status = DfsStatus::Success;
            return DfsStatus::Success;
        } else {
            context.last_status = DfsStatus::FullNoLoop;
            return DfsStatus::FullNoLoop;
        }
    }

    // If it can only be one connection, try it
    if pcb[r][c] == '.'
        && let Some(square) = try_deduce_square(pcb, r, c)
        && let Some(dir) = get_direction(from, square)
    {
        pcb[r][c] = square;
        let (new_r, new_c, new_from) = match dir {
            Direction::Up => (r - 1, c, Direction::Down),
            Direction::Down => (r + 1, c, Direction::Up),
            Direction::Left => (r, c - 1, Direction::Right),
            Direction::Right => (r, c + 1, Direction::Left),
        };
        // println!("Connection '{}' forced at [{}][{}], testing direction {:?}", square, r, c, dir);
        let status = close_loop_dfs(
            pcb,
            new_r,
            new_c,
            new_from,
            remaining - 1,
            visited,
            visited_check,
            context,
        );
        if status == DfsStatus::Success {
            context.last_status = DfsStatus::Success;
            return DfsStatus::Success;
        } else {
            // Fallthrough, reset to unknown
            pcb[r][c] = '.';
            visited[new_r][new_c] = false;
            return status;
        }
    }

    // Test each direction
    for direction in directions {
        if direction != from {
            match direction {
                Direction::Up => {
                    if r > 0 && can_go_down(pcb, r - 1, c) && !visited[r - 1][c] {
                        // Boundary check
                        // Unknown case: Test writing this direction
                        if pcb[r][c] == '.' {
                            pcb[r][c] = get_connecting_square(from, direction);
                            // println!("({}) Testing from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r - 1, c);
                            if close_loop_dfs(
                                pcb,
                                r - 1,
                                c,
                                Direction::Down,
                                remaining - 1,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            } else {
                                // Fallthrough, reset to unknown
                                pcb[r][c] = '.';
                            }
                        } else if can_go_up(pcb, r, c) {
                            // Known case: test if the loop can be followed
                            // println!("({}) Connected to existing part from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r - 1, c);
                            if close_loop_dfs(
                                pcb,
                                r - 1,
                                c,
                                Direction::Down,
                                remaining,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            }
                        }
                        visited[r - 1][c] = false;
                    } else {
                        // println!("Can't go {:?} from [{}][{}]", direction, r, c);
                    }
                }
                Direction::Down => {
                    if r < pcb.len() - 1 && can_go_up(pcb, r + 1, c) && !visited[r + 1][c] {
                        // Boundary check
                        // Unknown case: Test writing this direction
                        if pcb[r][c] == '.' {
                            pcb[r][c] = get_connecting_square(from, direction);
                            // println!("({}) Testing from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r + 1, c);
                            if close_loop_dfs(
                                pcb,
                                r + 1,
                                c,
                                Direction::Up,
                                remaining - 1,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            } else {
                                // Fallthrough, reset to unknown
                                pcb[r][c] = '.';
                            }
                        } else if can_go_down(pcb, r, c) {
                            // Known case: test if the loop can be followed
                            // println!("({}) Connected to existing part from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r + 1, c);
                            if close_loop_dfs(
                                pcb,
                                r + 1,
                                c,
                                Direction::Up,
                                remaining,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            }
                        }
                        visited[r + 1][c] = false;
                    } else {
                        // println!("Can't go {:?} from [{}][{}]", direction, r, c);
                    }
                }
                Direction::Left => {
                    if c > 0 && can_go_right(pcb, r, c - 1) && !visited[r][c - 1] {
                        // Boundary check
                        // Unknown case: Test writing this direction
                        if pcb[r][c] == '.' {
                            pcb[r][c] = get_connecting_square(from, direction);
                            // println!("({}) Testing from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r, c - 1);
                            if close_loop_dfs(
                                pcb,
                                r,
                                c - 1,
                                Direction::Right,
                                remaining - 1,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            } else {
                                // Fallthrough, reset to unknown
                                visited[r][c - 1] = false;
                                pcb[r][c] = '.';
                            }
                        } else if can_go_left(pcb, r, c) {
                            // Known case: test if the loop can be followed
                            // println!("({}) Connected to existing part from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r, c - 1);
                            if close_loop_dfs(
                                pcb,
                                r,
                                c - 1,
                                Direction::Right,
                                remaining,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            }
                        }
                        visited[r][c - 1] = false;
                    } else {
                        // println!("Can't go {:?} from [{}][{}]", direction, r, c);
                    }
                }
                Direction::Right => {
                    if c < pcb[0].len() - 1 && can_go_left(pcb, r, c + 1) && !visited[r][c + 1] {
                        if pcb[r][c] == '.' {
                            pcb[r][c] = get_connecting_square(from, direction);
                            // println!("({}) Testing from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r, c + 1);
                            if close_loop_dfs(
                                pcb,
                                r,
                                c + 1,
                                Direction::Left,
                                remaining - 1,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            } else {
                                pcb[r][c] = '.';
                            }
                        } else if can_go_right(pcb, r, c) {
                            // println!("({}) Connected to existing part from [{}][{}] '{}' {:?} to [{}][{}]", remaining, r, c, pcb[r][c], direction, r, c + 1);
                            if close_loop_dfs(
                                pcb,
                                r,
                                c + 1,
                                Direction::Left,
                                remaining,
                                visited,
                                visited_check,
                                context,
                            ) == DfsStatus::Success
                            {
                                return DfsStatus::Success;
                            }
                        }
                        visited[r][c + 1] = false;
                    } else {
                        // println!("Can't go {:?} from [{}][{}]", direction, r, c);
                    }
                }
            }
        }
    }

    context.last_status = DfsStatus::NoneFound;
    DfsStatus::NoneFound
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ConnectionCheck {
    Unknown,
    Visited,
    Blocked,
    Section(usize),
}

// Checks the graph for any holes that are unconnected
fn are_there_any_blocked_off_areas(
    pcb: &Vec<Vec<char>>,
    visited: &Vec<Vec<bool>>,
    check: &mut Vec<Vec<ConnectionCheck>>,
    check_queue: &mut Vec<(usize, usize)>,
) -> bool {
    let rows = pcb.len();
    let cols = pcb[0].len();
    for r in 0..rows {
        for c in 0..cols {
            if visited[r][c] {
                check[r][c] = ConnectionCheck::Visited;
            } else if pcb[r][c] == '#' {
                check[r][c] = ConnectionCheck::Blocked;
            } else {
                check[r][c] = ConnectionCheck::Unknown;
            }
        }
    }

    check_queue.clear();
    let mut sections = 0;

    for r in 0..rows {
        for c in 0..cols {
            // Process this square
            if check[r][c] == ConnectionCheck::Unknown {
                // Fill in section with everything connected
                sections += 1;
                check_queue.push((r, c));
            }

            while !check_queue.is_empty() {
                let (r_next, c_next) = check_queue.pop().unwrap();
                if check[r_next][c_next] == ConnectionCheck::Unknown {
                    check[r_next][c_next] = ConnectionCheck::Section(sections);
                    // Add and test each of the next ones
                    // Up
                    if r_next > 0 && check[r_next - 1][c_next] == ConnectionCheck::Unknown {
                        check_queue.push((r_next - 1, c_next));
                    }
                    // Down
                    if r_next < rows - 1 && check[r_next + 1][c_next] == ConnectionCheck::Unknown {
                        check_queue.push((r_next + 1, c_next));
                    }
                    // Left
                    if c_next > 0 && check[r_next][c_next - 1] == ConnectionCheck::Unknown {
                        check_queue.push((r_next, c_next - 1));
                    }
                    // Right
                    if c_next < cols - 1 && check[r_next][c_next + 1] == ConnectionCheck::Unknown {
                        check_queue.push((r_next, c_next + 1));
                    }
                }
            }
        }
    }

    if sections > 1 {
        // println!("PCB has a blocked off area! {} sections", sections);
        // _print_pcb_visited(&pcb, &visited);
        // _print_pcb_check(&check);
        true
    } else {
        false
    }
}

fn are_there_any_smaller_loops(pcb: &Vec<Vec<char>>) -> bool {
    let rows = pcb.len();
    let cols = pcb[0].len();

    for r in 0..rows {
        for c in 0..cols {
            // Check if [r][c] loops
            if small_loop_from(pcb, r, c) {
                println!("Smaller loop found! [{}][{}]", r, c);
                _print_pcb(pcb);
                return true;
            }
        }
    }

    false
}

fn small_loop_from(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    // Pick initial direction
    let (mut from, mut r_check, mut c_check) = match pcb[r][c] {
        '#' => {
            return false;
        }
        '.' => {
            return false;
        }
        'J' => (Direction::Down, r - 1, c),
        'L' => (Direction::Down, r - 1, c),
        '-' => (Direction::Right, r, c - 1),
        '|' => (Direction::Down, r - 1, c),
        '7' => (Direction::Up, r + 1, c),
        'F' => (Direction::Up, r + 1, c),
        _ => {
            panic!("AAH")
        }
    };

    while r != r_check || c != c_check {
        match get_direction(from, pcb[r_check][c_check]) {
            Some(Direction::Up) => {
                from = Direction::Down;
                r_check -= 1;
            }
            Some(Direction::Down) => {
                from = Direction::Up;
                r_check += 1;
            }
            Some(Direction::Left) => {
                from = Direction::Right;
                c_check -= 1;
            }
            Some(Direction::Right) => {
                from = Direction::Left;
                c_check += 1;
            }
            None => {
                // No loop, check next
                return false;
            }
        }
    }

    return true;
}

// Check if this PCB has a continuous loop
fn check_full_loop(pcb: &Vec<Vec<char>>) -> bool {
    // Test2
    // if pcb == &pcb_from("F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J") {

    // if pcb == &pcb_from("F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ") { // Test 1
    // println!("Found our PCB! Checking it...");
    let rows = pcb.len();
    let cols = pcb[0].len();

    // Create visited grid
    let mut visited: Vec<Vec<bool>> = Vec::with_capacity(rows);
    for _ in 0..rows {
        let mut row = Vec::with_capacity(cols);
        for _ in 0..cols {
            row.push(false);
        }
        visited.push(row);
    }

    // Start in top-left, coming from below, so go right
    let mut remaining = rows * cols;
    let mut from = Direction::Down;
    let mut r = 0;
    let mut c = 0;

    while remaining > 0 {
        visited[r][c] = true;
        match get_direction(from, pcb[r][c]) {
            Some(Direction::Up) => {
                r -= 1;
                from = Direction::Down;
            }
            Some(Direction::Down) => {
                r += 1;
                from = Direction::Up;
            }
            Some(Direction::Left) => {
                c -= 1;
                from = Direction::Right;
            }
            Some(Direction::Right) => {
                c += 1;
                from = Direction::Left;
            }
            None => {
                // println!("Full PCB failed to create a loop:");
                // _print_pcb(pcb);
                // _print_pcb_indices_visited(pcb, &visited);
                return false;
            }
        }
        remaining -= 1;
    }

    // println!("Printing visited:");
    // _print_pcb_indices(pcb, &visited);

    for r in 0..rows {
        for c in 0..cols {
            if !visited[r][c] && pcb[r][c] != '#' {
                return false;
            }
        }
    }

    true
    // } else {
    // false
    // }
}

// Returns the side from which this point was connected
// Gives 'None' if there was no connection or more than one connection
fn connected_from(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> Option<Direction> {
    let mut count: usize = 0;
    let up: bool = must_go_up(pcb, r, c);
    let down: bool = must_go_down(pcb, r, c);
    let left: bool = must_go_left(pcb, r, c);
    let right: bool = must_go_right(pcb, r, c);
    let udlr: [bool; 4] = [up, down, left, right];
    udlr.iter().for_each(|&dir| {
        if dir {
            count += 1
        }
    });

    // println!("Count: {}, UDLR: {:?}", count, udlr);

    if count == 1 {
        if up {
            return Some(Direction::Up);
        }
        if down {
            return Some(Direction::Down);
        }
        if left {
            return Some(Direction::Left);
        }
        if right {
            return Some(Direction::Right);
        }
    }

    None
}

fn calculate_pcb_print_time(pcb: &Vec<Vec<char>>) -> usize {
    let rows = pcb.len();
    let cols = pcb[0].len();

    let mut print_time: usize = 0;
    for r in 0..rows {
        for c in 0..cols {
            let position_factor = 1 + r + 1000 * c;
            let time = base_print_time(pcb[r][c]) * position_factor;
            print_time += time;
        }
    }

    print_time
}

fn base_print_time(c: char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn fill_pcb(pcb: &mut Vec<Vec<char>>) {
    let rows = pcb.len();
    let cols = pcb[0].len();
    let mut changed: bool = true;

    while changed {
        changed = false;
        for r in 0..rows {
            for c in 0..cols {
                if pcb[r][c] == '.'
                    && let Some(connector) = try_deduce_square(pcb, r, c)
                {
                    pcb[r][c] = connector;
                    changed = true;
                }
            }
        }
    }
}

fn fill_pcb_loop(pcb: &mut Vec<Vec<char>>) {
    let rows = pcb.len();
    let cols = pcb[0].len();
    let mut changed: bool = true;

    while changed {
        changed = false;
        for r in 0..rows {
            for c in 0..cols {
                if pcb[r][c] == '.'
                    && let Some(connector) = try_deduce_square_loop(pcb, r, c)
                {
                    pcb[r][c] = connector;
                    changed = true;
                }
            }
        }
    }
}

fn try_deduce_square_loop(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> Option<char> {
    if let Some(c) = try_deduce_square(pcb, r, c) {
        return Some(c);
    }
    let rows = pcb.len();
    let cols = pcb[0].len();

    let directions: [Direction; 4] = [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ];

    // If regular rule does not work, check if our neighbors have:
    // one open trace
    // one wall
    // two open
    // In this case, follow the trace to see if it pops out in one of the two open squares
    let mut can_lrud: [bool; 4] = [
        can_go_left(pcb, r, c),
        can_go_right(pcb, r, c),
        can_go_up(pcb, r, c),
        can_go_down(pcb, r, c),
    ];
    let must_lrud: [bool; 4] = [
        must_go_left(pcb, r, c),
        must_go_right(pcb, r, c),
        must_go_up(pcb, r, c),
        must_go_down(pcb, r, c),
    ];
    let mut can_count = 0usize;
    let mut must_count = 0usize;
    can_lrud.iter().for_each(|dir| {
        if *dir {
            can_count += 1
        }
    });
    must_lrud.iter().for_each(|dir| {
        if *dir {
            must_count += 1
        }
    });
    if can_count == 3 && must_count == 1 {
        // One wall and one trace!
        // Find the trace direction

        for (&must, &dir) in must_lrud.iter().zip(directions.iter()) {
            if must {
                // This direction is the one!
                // Follow the trace
                let (out_r, out_c) = match dir {
                    Direction::Left => follow_from(pcb, r, c - 1, Direction::Right).unwrap(),
                    Direction::Right => follow_from(pcb, r, c + 1, Direction::Left).unwrap(),
                    Direction::Up => follow_from(pcb, r - 1, c, Direction::Down).unwrap(),
                    Direction::Down => follow_from(pcb, r + 1, c, Direction::Up).unwrap(),
                };

                // println!("\n[{}][{}]: Trying to deduce square loop... Can: {:?}, Must: {:?}", r, c, can_lrud, must_lrud);
                // _print_pcb_indices(pcb);
                // println!("Followed line to [{}][{}]", out_r, out_c);

                // See which direction we should treat as a wall
                if out_r == r {
                    if c > 0 && out_c == c - 1 {
                        // Left
                        can_lrud[0] = false;
                    }
                    if c < cols - 1 && out_c == c + 1 {
                        // Right
                        can_lrud[1] = false;
                    }
                } else if out_c == c {
                    if r > 0 && out_r == r - 1 {
                        // Up
                        can_lrud[2] = false;
                    }
                    if r < rows - 1 && out_r == r + 1 {
                        // Down
                        can_lrud[3] = false;
                    }
                }

                // And send it!
                match can_lrud {
                    [true, true, false, false] => {
                        return Some('-'); // L-R
                    }
                    [true, false, true, false] => {
                        return Some('J'); // L-U
                    }
                    [true, false, false, true] => {
                        return Some('7'); // L-D
                    }
                    [false, true, true, false] => {
                        return Some('L'); // R-U
                    }
                    [false, true, false, true] => {
                        return Some('F'); // R-D
                    }
                    [false, false, true, true] => {
                        return Some('|'); // U-D
                    }
                    _ => {}
                }
            }
        }
    }

    None
}

/// Follow the PCB trace to see where it pops out
fn follow_from(
    pcb: &Vec<Vec<char>>,
    mut r: usize,
    mut c: usize,
    mut from: Direction,
) -> Option<(usize, usize)> {
    for _ in 0..pcb.len() * pcb[0].len() {
        // Only bounding for completenes, it should always pop out
        match get_direction(from, pcb[r][c]) {
            Some(Direction::Up) => {
                from = Direction::Down;
                r -= 1;
            }
            Some(Direction::Down) => {
                from = Direction::Up;
                r += 1;
            }
            Some(Direction::Left) => {
                from = Direction::Right;
                c -= 1;
            }
            Some(Direction::Right) => {
                from = Direction::Left;
                c += 1;
            }
            None => {
                return Some((r, c));
            }
        }
    }

    return None;
}

fn try_deduce_square(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> Option<char> {
    let must_lrud: (bool, bool, bool, bool) = (
        must_go_left(pcb, r, c),
        must_go_right(pcb, r, c),
        must_go_up(pcb, r, c),
        must_go_down(pcb, r, c),
    );
    match must_lrud {
        (true, true, false, false) => {
            return Some('-'); // L-R
        }
        (true, false, true, false) => {
            return Some('J'); // L-U
        }
        (true, false, false, true) => {
            return Some('7'); // L-D
        }
        (false, true, true, false) => {
            return Some('L'); // R-U
        }
        (false, true, false, true) => {
            return Some('F'); // R-D
        }
        (false, false, true, true) => {
            return Some('|'); // U-D
        }
        _ => {}
    }

    let can_lrud: (bool, bool, bool, bool) = (
        can_go_left(pcb, r, c),
        can_go_right(pcb, r, c),
        can_go_up(pcb, r, c),
        can_go_down(pcb, r, c),
    );
    if r == 0 && c == 1 {
        // println!("[{}][{}] = L: {}, R: {}, U: {}, D: {}", r, c, can_lrud.0, can_lrud.1, can_lrud.2, can_lrud.3);
    }
    match can_lrud {
        (true, true, false, false) => {
            Some('-') // L-R
        }
        (true, false, true, false) => {
            Some('J') // L-U
        }
        (true, false, false, true) => {
            Some('7') // L-D
        }
        (false, true, true, false) => {
            Some('L') // R-U
        }
        (false, true, false, true) => {
            Some('F') // R-D
        }
        (false, false, true, true) => {
            Some('|') // U-D
        }
        _ => None,
    }
}

fn must_go_left(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    c != 0 && CONNECTS_RIGHT.contains(&pcb[r][c - 1])
}

fn must_go_right(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    match pcb[r].get(c + 1) {
        Some(square) => CONNECTS_LEFT.contains(square),
        None => false,
    }
}

fn must_go_up(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    r != 0 && CONNECTS_DOWN.contains(&pcb[r - 1][c])
}

fn must_go_down(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    match pcb.get(r + 1) {
        Some(row) => CONNECTS_UP.contains(&row[c]),
        None => false,
    }
}

fn can_go_left(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    c != 0 && (CONNECTS_RIGHT.contains(&pcb[r][c - 1]) || pcb[r][c - 1] == '.')
}

fn can_go_right(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    match pcb[r].get(c + 1) {
        Some(square) => CONNECTS_LEFT.contains(square) || pcb[r][c + 1] == '.',
        None => false,
    }
}

fn can_go_up(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    r != 0 && (CONNECTS_DOWN.contains(&pcb[r - 1][c]) || pcb[r - 1][c] == '.')
}

fn can_go_down(pcb: &Vec<Vec<char>>, r: usize, c: usize) -> bool {
    match pcb.get(r + 1) {
        Some(row) => CONNECTS_UP.contains(&row[c]) || pcb[r + 1][c] == '.',
        None => false,
    }
}

fn pcb_from(input: &str) -> Vec<Vec<char>> {
    let mut pcb: Vec<Vec<char>> = Vec::new();

    for line in input.lines() {
        pcb.push(line.trim().to_string().chars().collect());
    }

    pcb
}

fn _print_pcb(pcb: &Vec<Vec<char>>) {
    for row in pcb {
        for c in row {
            print!("{}", c);
        }
        println!("");
    }
}

fn _print_pcb_check(pcb: &Vec<Vec<ConnectionCheck>>) {
    for row in pcb {
        for c in row {
            match c {
                ConnectionCheck::Blocked => print!("#"),
                ConnectionCheck::Unknown => print!("?"),
                ConnectionCheck::Visited => print!("x"),
                ConnectionCheck::Section(s) => print!("{}", s.to_string()),
            };
        }
        println!("");
    }
}

fn _print_pcb_visited(pcb: &Vec<Vec<char>>, visited: &Vec<Vec<bool>>) {
    for (r, row) in pcb.iter().enumerate() {
        for (c, col) in row.iter().enumerate() {
            print!("{}", if visited[r][c] { 'x' } else { *col });
        }
        println!("");
    }
}

fn _print_pcb_indices(pcb: &Vec<Vec<char>>) {
    for (r, row) in pcb.iter().enumerate() {
        // Top indices
        if r == 0 {
            print!(" ");
            for c in 0..row.len() {
                print!("{}", c);
            }
            println!("");
        }

        // Side index
        print!("{}", r);
        // Row
        for (_c, col) in row.iter().enumerate() {
            print!("{}", col);
        }

        println!("");
    }
}

fn _print_pcb_indices_visited(pcb: &Vec<Vec<char>>, visited: &Vec<Vec<bool>>) {
    for (r, row) in pcb.iter().enumerate() {
        // Top indices
        if r == 0 {
            print!(" ");
            for c in 0..row.len() {
                print!("{}", c);
            }
            // Visited copy
            print!("  ");
            for c in 0..row.len() {
                print!("{}", c);
            }

            println!("");
        }

        // Side index
        print!("{}", r);
        // Row
        for (_c, col) in row.iter().enumerate() {
            print!("{}", col);
        }

        // Visited copy
        print!("  ");
        for (c, col) in row.iter().enumerate() {
            print!("{}", if visited[r][c] { 'x' } else { *col });
        }

        println!("");
    }
}

#[cfg(test)]
mod tests {
    use crate::y2026::day9::{
        _print_pcb, Direction, calculate_pcb_print_time, close_pcb_loop_by_grid,
        close_pcb_loop_with_dfs, connected_from, fill_pcb, pcb_from,
    };

    const TEST1: &str = "F..#..\n......\nF...F.\nL..7..\n......\n...#..";
    const FILLED1: &str = "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ";
    const TIME1: usize = 290521;
    const CLOSED1: &str = "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ";

    const TEST2: &str = "...\n.#.\n...";
    const FILLED2: &str = "F-7\n|#|\nL-J";
    const TIME2: usize = 50104;

    const TEST3: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";
    const FILLED3: &str = "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J";
    const TIME3: usize = 1853455;
    const CLOSED3: &str = "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J";

    #[test]
    fn test_all_parts() {
        let mut pcb1 = pcb_from(TEST1);
        let filled1 = pcb_from(FILLED1);
        let closed1 = pcb_from(CLOSED1);
        fill_pcb(&mut pcb1);
        _print_pcb(&pcb1);
        println!("");
        _print_pcb(&filled1);
        assert_eq!(pcb1, filled1);
        assert_eq!(calculate_pcb_print_time(&pcb1), TIME1);
        close_pcb_loop_by_grid(&mut pcb1);
        // close_pcb_loop_with_dfs(&mut pcb1);
        assert_ne!(pcb1, filled1);
        _print_pcb(&pcb1);
        println!("");
        _print_pcb(&closed1);
        assert_eq!(pcb1, closed1);

        println!("\n");

        let mut pcb2 = pcb_from(TEST2);
        let filled2 = pcb_from(FILLED2);
        fill_pcb(&mut pcb2);
        _print_pcb(&pcb2);
        println!("");
        _print_pcb(&filled2);
        assert_eq!(pcb2, filled2);
        assert_eq!(calculate_pcb_print_time(&pcb2), TIME2);

        println!("\n");

        let mut pcb3 = pcb_from(TEST3);
        let filled3 = pcb_from(FILLED3);
        let closed3 = pcb_from(CLOSED3);
        fill_pcb(&mut pcb3);
        _print_pcb(&pcb3);
        println!("");
        _print_pcb(&filled3);
        assert_eq!(pcb3, filled3);
        assert_eq!(calculate_pcb_print_time(&pcb3), TIME3);
        close_pcb_loop_with_dfs(&mut pcb3);
        assert_ne!(pcb3, filled3);
        _print_pcb(&pcb3);
        println!("");
        _print_pcb(&closed3);
        assert_eq!(pcb3, closed3);
    }

    #[test]
    fn test_connected_from() {
        let mut pcb1 = pcb_from(TEST1);
        fill_pcb(&mut pcb1);
        assert_eq!(connected_from(&pcb1, 0, 0), None);
        assert_eq!(connected_from(&pcb1, 1, 1), Some(Direction::Left));
        assert_eq!(connected_from(&pcb1, 2, 2), Some(Direction::Right));
        assert_eq!(connected_from(&pcb1, 4, 2), Some(Direction::Down));
    }
}
