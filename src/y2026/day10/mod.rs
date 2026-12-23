pub(crate) fn solve_day10() {
    // Get input: Maps of robots
    let input = include_str!("day10-input.txt");
    // let input = include_str!("day10-test.txt");

    let mut regions = get_regions(input);

    let distances = find_distances(&mut regions);
    println!("Distances: {:?}", distances);

    // Part 1: Multiply the sum of all the distances
    let distance_product = calculate_instruction_product(&distances);
    println!("Product of distances: {}", distance_product);// 41269702656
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

fn find_distances(regions: &mut Vec<Vec<Vec<char>>>) -> Vec<Vec<usize>> {
    let mut distances = Vec::new();

    for region in regions {
        let mut steps: Vec<(usize, usize)> = Vec::new();
        print_region(region);
        // let rows = region.len();
        let cols = region[0].len();
        let mut count: usize = 1;
    
        // Starting condition: @ robots (all on second line)
        for c in 1..cols {
            if region[1][c] == '@' {
                // Check sides - actually only right and down
                if region[1][c+1] == '.' {
                    steps.push((1, c+1));
                    region[1][c+1] = 'x';
                }
                if region[2][c] == '.' {
                    steps.push((2, c));
                    region[2][c] = 'x';
                }
            }
        }

        let mut dists = Vec::with_capacity(steps.len());

        while !steps.is_empty() {
            let mut next_steps: Vec<(usize, usize)> = Vec::new();
            for (r, c) in steps {
                // Check all directions
                if region[r-1][c] == '.' { // Up
                    next_steps.push((r-1, c));
                    region[r-1][c] = 'x';
                }
                if region[r+1][c] == '.' { // Down
                    next_steps.push((r+1, c));
                    region[r+1][c] = 'x';
                }
                if region[r][c-1] == '.' { // Left
                    next_steps.push((r, c-1));
                    region[r][c-1] = 'x';
                }
                if region[r][c+1] == '.' { // Right
                    next_steps.push((r, c+1));
                    region[r][c+1] = 'x';
                }

                // End condition
                if region[r-1][c] == 'S' { // Up
                    dists.push(count + 1);
                }
                if region[r+1][c] == 'S' { // Down
                    dists.push(count + 1);
                }
                if region[r][c-1] == 'S' { // Left
                    dists.push(count + 1);
                }
                if region[r][c+1] == 'S' { // Right
                    dists.push(count + 1);
                }
            }
            steps = next_steps;
            count += 1;
        }

        distances.push(dists);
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

fn print_region(region: &Vec<Vec<char>>) {
    for row in region {
        for c in row {
            print!("{}", c);
        }
        println!("");
    }
}