pub(crate) fn solve_day6() {
    // Get input: list of lights' connections in square grid
    let input = include_str!("day6-input.txt").trim();
    // let input = include_str!("day6-test.txt").trim();

    // Allocate space for connections
    let approx_count = input.lines().count() * 2;

    // Connections[n] is a list of connections to that light number
    // (there will be no zero, that's fine)
    // Bidirectional
    let mut connections: Vec<Light> = Vec::with_capacity(approx_count);
    for n in 0..approx_count {
        connections.push(Light::new(n));
    }

    // Fill in connections
    let count = parse_connections(input, &mut connections);
    let side_len = (count as f64).sqrt() as usize;
    if side_len * side_len != count {
        panic!(
            "Square side length {} does not yield {} elements!",
            side_len, count
        );
    }
    println!("{} IDs. Side len of {}.\n", count, side_len);

    // Create a grid from these connections
    let grid = create_grid(side_len, &mut connections);
    let middle = grid[side_len / 2][side_len / 2];
    println!("Middle light: {:?}\n", middle.unwrap()); // 887

    // Part 2: Orientation
    // Find the orientation of the light with ID 2026 based on putting lights 1, 2, and 3 at the following:
    let light1_target = Point { x: 47, y: 30 };
    let light2_target = Point { x: 29, y: 59 };
    let light3_target = Point { x: 56, y: 35 };
    // TESTS
    // let light1_target = Point { x: 11, y: 20 };
    // let light2_target = Point { x: 10, y: 22 };
    // let light3_target = Point { x: 12, y: 20 };

    let light2026_transformed_position: Point = orientated_position(
        &connections,
        &grid,
        light1_target,
        light2_target,
        light3_target,
        2026,
    );
    println!(
        "\nTransformed light 2026 point: {:?}",
        light2026_transformed_position
    ); // 30, 53
}

// Get the position of the requsted point
fn orientated_position(
    connections: &Vec<Light>,
    grid: &Vec<Vec<Option<usize>>>,
    light1_target: Point,
    light2_target: Point,
    light3_target: Point,
    id_to_get: usize,
) -> Point {
    // Let's check the current positions
    let light1_pos = connections[1].position(&grid); // (13, 4)
    let light2_pos = connections[2].position(&grid); // (31, 33)
    let light3_pos = connections[3].position(&grid); // (4, 9)
    let light_id_pos = connections[2026].position(&grid); // (30, 27)

    println!(
        "Light 1: Current position = {:?}, Target position = {:?}",
        light1_pos, light1_target
    ); // (13,  4) -> (47, 30)
    println!(
        "Light 2: Current position = {:?}, Target position = {:?}",
        light2_pos, light2_target
    ); // (31, 33) -> (29, 59)
    println!(
        "Light 3: Current position = {:?}, Target position = {:?}",
        light3_pos, light3_target
    ); // ( 4,  9) -> (56, 35)
    println!("Light {}: Current position = {:?}", id_to_get, light_id_pos);

    let from: [[f64; 3]; 3] = [
        [
            light1_pos.x as f64,
            light2_pos.x as f64,
            light3_pos.x as f64,
        ],
        [
            light1_pos.y as f64,
            light2_pos.y as f64,
            light3_pos.y as f64,
        ],
        [1.0, 1.0, 1.0],
    ];
    // println!("\nFrom:\n{:?}", from);
    let a = from[0][0];
    let b = from[0][1];
    let c = from[0][2];
    let d = from[1][0];
    let e = from[1][1];
    let f = from[1][2];
    let g = from[2][0];
    let h = from[2][1];
    let i = from[2][2];

    let to_mat: [[f64; 3]; 3] = [
        [
            light1_target.x as f64,
            light2_target.x as f64,
            light3_target.x as f64,
        ],
        [
            light1_target.y as f64,
            light2_target.y as f64,
            light3_target.y as f64,
        ],
        [1.0, 1.0, 1.0],
    ];
    // println!("To:\n{:?}", to_mat);

    // let from_det = from[0][0] * (from[1][1] * from[2][2] - from[1][2] * from[2][1]) - from[0][1] * (from[1][0] * from[2][2] - from[1][2] * from[2][0]) + from[0][2] * (from[1][0] * from[2][1] - from[1][1] * from[2][0]);
    let from_det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    // println!("From determinant: {}", from_det);

    let mut from_inv: [[f64; 3]; 3] = [
        [e * i - f * h, c * h - b * i, b * f - c * e],
        [f * g - d * i, a * i - c * g, c * d - a * f],
        [d * h - e * g, b * g - a * h, a * e - b * d],
    ];
    // println!("\nFrom inverse (before det):\n{:?}", from_inv);
    for i in 0..3 {
        for j in 0..3 {
            from_inv[i][j] = from_inv[i][j] / from_det;
        }
    }
    // println!("\nFrom inverse:\n{:?}", from_inv);

    let transformation = matrix_multiply(&to_mat, &from_inv);
    // println!("\nTransform:\n{:?}", transformation);
    // -1  0  60
    //  0  1  26
    //  0  0  1

    let p2026_vec = [light_id_pos.x as f64, light_id_pos.y as f64, 1.0];

    let transformed_p2026 = matrix_vector_multiply(&transformation, &p2026_vec);

    Point {
        x: transformed_p2026[0] as usize,
        y: transformed_p2026[1] as usize,
    }
}

fn matrix_multiply(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];

    for r in 0..3 {
        for c in 0..3 {
            for i in 0..3 {
                out[r][c] += a[r][i] * b[i][c];
            }
        }
    }

    out
}

fn matrix_vector_multiply(a: &[[f64; 3]; 3], b: &[f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];

    for r in 0..3 {
        for i in 0..3 {
            out[r] += a[r][i] * b[i];
        }
    }

    out
}

#[derive(Debug)]
struct Light {
    num: usize,
    added: bool,
    connected: Vec<usize>,
}

impl Light {
    fn new(num: usize) -> Self {
        Self {
            num,
            added: false,
            connected: Vec::with_capacity(4),
        }
    }

    fn connect(&mut self, to: usize) {
        if !self.connected.contains(&to) {
            self.connected.push(to);
        }
    }

    fn add_to_grid(&mut self, grid: &mut Vec<Vec<Option<usize>>>, point: &Point) {
        if self.added {
            panic!("Point already added! {:?}", self);
        }

        self.added = true;
        grid[point.y][point.x] = Some(self.num);

        // println!("Adding point {} to [{}][{}]!", self.num, point.y, point.x);
    }

    fn position(&self, grid: &Vec<Vec<Option<usize>>>) -> Point {
        for (y, row) in grid.iter().enumerate() {
            for (x, light) in row.iter().enumerate() {
                if let Some(idx) = light
                    && *idx == self.num
                {
                    return Point { x, y };
                }
            }
        }

        panic!("Not found!");
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn down(&self) -> Self {
        Self {
            x: self.x,
            y: self.y + 1,
        }
    }

    fn up(&self) -> Self {
        Self {
            x: self.x,
            y: self.y - 1,
        }
    }

    fn right(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y,
        }
    }

    fn left(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y,
        }
    }
}

struct BorderTraversal {
    point: Point,
    side_len: usize,
}

impl Iterator for BorderTraversal {
    type Item = Point;

    fn next(&mut self) -> Option<Self::Item> {
        // Start at (0, 0)
        // Right (+x) -> Down (+y) -> Left (-x) -> Up (-y)
        // Ex:
        // RRRD
        // x  D
        // U  D
        // ULLL
        if self.point == (Point { x: 0, y: 1 }) {
            None
        } else {
            // Top
            if self.point.y == 0 && self.point.x < self.side_len - 1 {
                // Top: Move Right
                self.point = self.point.right();
            } else if self.point.x == self.side_len - 1 && self.point.y < self.side_len - 1 {
                // Right: Move down
                self.point = self.point.down();
            } else if self.point.y == self.side_len - 1 && self.point.x > 0 {
                // Bottom: Move left
                self.point = self.point.left();
            } else if self.point.x == 0 && self.point.y > 0 {
                // Left: Move up
                self.point = self.point.up();
            } else {
                panic!(
                    "The point left the border! Side len: {}, {:?}",
                    self.side_len, self.point
                );
            }

            Some(self.point)
        }
    }
}

fn create_grid(side_len: usize, connections: &mut Vec<Light>) -> Vec<Vec<Option<usize>>> {
    // Create empty grid
    let mut grid: Vec<Vec<Option<usize>>> = Vec::with_capacity(side_len);
    for _ in 0..side_len {
        let mut row: Vec<Option<usize>> = Vec::with_capacity(side_len);
        row.resize_with(side_len, || None);
        grid.push(row);
    }

    // Fill in outer border
    fill_in_outer_border(side_len, connections, &mut grid);

    // Fill in all the middle pieces
    fill_in_middle(side_len, connections, &mut grid);

    grid
}

fn fill_in_middle(
    side_len: usize,
    connections: &mut Vec<Light>,
    grid: &mut Vec<Vec<Option<usize>>>,
) {
    // Loop through all the inner grid indices
    for y in 1..side_len - 1 {
        for x in 1..side_len - 1 {
            if grid[y][x].is_none() {
                // Look at the common connections above and left of the spot
                let above = &connections[grid[y - 1][x].unwrap()];
                let left = &connections[grid[y][x - 1].unwrap()];

                let new_connected =
                    find_common_unused_connection(&above.connected, &left.connected, connections);
                connections[new_connected].add_to_grid(grid, &(Point { x, y }));
            }
        }
    }
}

fn find_common_unused_connection(
    list1: &Vec<usize>,
    list2: &Vec<usize>,
    connections: &Vec<Light>,
) -> usize {
    for idx in list1 {
        if list2.contains(idx) && !connections[*idx].added {
            return *idx;
        }
    }

    panic!("No common unused connection found!");
}

fn fill_in_outer_border(
    side_len: usize,
    connections: &mut Vec<Light>,
    grid: &mut Vec<Vec<Option<usize>>>,
) {
    // Find first square with 2 connections and go around from there
    let mut prev_light = find_first_with_n_open_connections(connections, 2);
    let origin = Point { x: 0, y: 0 };

    // Add this point to the grid
    connections[prev_light].add_to_grid(grid, &origin);

    for point in (BorderTraversal {
        point: origin,
        side_len,
    }) {
        // Find the next point which borders the previous one
        prev_light = get_next_edge_point(&connections[prev_light].connected, connections, grid);
        connections[prev_light].add_to_grid(grid, &point);
    }
}

// connected: list of all candidate points, the connected points to the last added
fn get_next_edge_point(
    connected: &Vec<usize>,
    connections: &Vec<Light>,
    grid: &Vec<Vec<Option<usize>>>,
) -> usize {
    // Edge points can either be in the middle or the corner
    // Middle: 3 total connections, one should already be added
    // Corner: 2 total connections, one should already be added
    for &idx in connected {
        // Evaluate if each point is a possible connection
        let candidate = &connections[idx];
        if !candidate.added && candidate.connected.len() <= 3 {
            let mut connections_added = 0;
            let mut connections_not_added = 0;
            for &connection in &candidate.connected {
                if connections[connection].added {
                    connections_added += 1;
                } else {
                    connections_not_added += 1;
                }
            }
            if connections_added >= 1 && connections_not_added >= 1 {
                return idx;
            }
        }
    }

    print_grid(grid);
    panic!("No candidates found!");
}

fn find_first_with_n_open_connections(connections: &Vec<Light>, n: usize) -> usize {
    for (idx, light) in connections.iter().enumerate() {
        let mut count = 0;
        // Count free connections for this light
        for &connected_idx in &light.connected {
            if !connections[connected_idx].added {
                count += 1;
            }
        }
        if count == n {
            return idx;
        }
    }

    panic!("Couldn't find any!");
}

// Fills in the connections data structure
// Returns the highest ID seen
fn parse_connections(input: &str, connections: &mut Vec<Light>) -> usize {
    for line in input.lines() {
        let (idx, connected) = parse_line(line.trim());
        for n in connected {
            connections[idx].connect(n);
            connections[n].connect(idx);
        }
    }

    let mut count = 0;
    for c in connections {
        if c.connected.len() > 0 {
            count += 1;
        }
    }

    count
}

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let mut connect_split = line.split('-');
    let idx = usize::from_str_radix(connect_split.next().unwrap(), 10).unwrap();
    let connected_str = connect_split.next().unwrap();
    let mut connected: Vec<usize> = Vec::with_capacity(4);
    for n in connected_str.split(',') {
        connected.push(usize::from_str_radix(n, 10).unwrap());
    }
    (idx, connected)
}

fn print_grid(grid: &Vec<Vec<Option<usize>>>) {
    for row in grid {
        for c in row {
            match c {
                Some(idx) => {
                    print!("{:6}", *idx);
                }
                None => {
                    print!("     x");
                }
            }
        }
        println!("")
    }
}
