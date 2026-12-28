use std::fs::File;
use std::io::Write;

pub(crate) fn solve_day7() {
    // Get puzzle input: instructions to find the SHOVEL
    let input = include_str!("day7-input.txt");
    // let input = include_str!("day7-test.txt");
    let lines = input.lines();

    let mut points: Vec<Point> = Vec::new();

    // Fill in map of points' directions
    for line in lines {
        // Make a new Point from this line
        let mut point = Point::from(line);
        let name = point.name.clone();

        // Merge any existing point into this structure
        if let Some(prev_point) = get_mut_point(&mut points, &name) {
            point.merge(prev_point, false);
        }

        // Create any other points from this one that are not yet tracked
        point.create_all_points(&mut points);

        // Add this point to the map
        if let Some(existing) = points.iter_mut().find(|p| p.name == name) {
            *existing = point;
        } else {
            points.push(point);
        }
    }

    collapse_duplicates(&mut points);

    // Get data on the data set:
    let mut instr_counts: [usize; 10] = [0; 10];
    for point in &points {
        let count = point.directions.len();
        instr_counts[count] += 1;
        // if count > 2 {
        //     println!("Count: {} - {:?}", count, point);
        // }
    }
    println!("Instruction counts:");
    for (i, c) in instr_counts.iter().enumerate() {
        println!("{} instructions: {} points", i, *c);
    }

    // Count unknowns for points with no data
    let mut unknowns: Vec<String> = Vec::with_capacity(points.len());
    for point in &points {
        if point.location.is_none() {
            unknowns.push(point.name.clone());
        }
    }

    // Loop through all remaining unknowns until each point is determined
    let mut i = 0;
    let mut prev_count = unknowns.len();
    while !unknowns.is_empty() {
        i += 1;
        println!("Loop {}: {} unknowns", i, unknowns.len());
        let mut new_unknowns: Vec<String> = Vec::with_capacity(unknowns.len());
        for name in unknowns {
            let location = evaluate_point(&points, &name);
            if location.is_some() {
                get_mut_point(&mut points, &name).unwrap().location = location;
            } else {
                new_unknowns.push(name);
            }
        }
        unknowns = new_unknowns;
        evaluate_betweens(&mut points, &mut unknowns);
        if unknowns.len() == prev_count {
            println!("Two loops in a row had {} unknowns!", prev_count);
            // for unknown in unknowns {
            //     println!("{:?}", get_point(&points, &unknown).unwrap());
            // }
            break;
        }
        prev_count = unknowns.len();
    }

    println!("Ended with {} unknowns", prev_count);

    // Part 1: Find the shovel!
    let shovel = get_point(&points, &"SHOVEL".to_string()).unwrap();
    println!("Found the shovel! {:?}", shovel); // 17193,13857

    // Part 2: Find the X!
    let x = get_point(&points, &"X".to_string()).unwrap();
    if x.location.is_some() {
        println!("Found the X! {:?}", x);
        return;
    }
    println!("Did not find the X :( {:?}", x);
    println!("Well, time to use matrices I guess...");

    let (mut x_mat, mut y_mat) = matrices_from_points(&points);
    x_mat.gauss_jordan_elimination();
    y_mat.gauss_jordan_elimination();

    let shovel_coord = find_coord(&points, &"SHOVEL".to_string(), &x_mat, &y_mat).unwrap();
    println!("Checking the shovel: {:?}", shovel_coord);

    println!("Now to find the X...");

    // (10066, 19624)
    let x_coord = find_coord(&points, &"X".to_string(), &x_mat, &y_mat);
    if let Some(coords) = x_coord {
        println!("Got the X! {:?}", coords);
    } else {
        println!("No X... Writing out the x matrix:\n");
        let _ = x_mat.write_to_file(&"x_mat.csv".to_string());
    }
}

fn get_point<'a>(points: &'a Vec<Point>, name: &String) -> Option<&'a Point> {
    points.iter().find(|p| p.name == *name)
}

fn get_mut_point<'a>(points: &'a mut Vec<Point>, name: &String) -> Option<&'a mut Point> {
    points.iter_mut().find(|p| p.name == *name)
}

fn point_idx(points: &Vec<Point>, name: &String) -> usize {
    point_try_idx(points, name).unwrap()
}

fn point_try_idx(points: &Vec<Point>, name: &String) -> Option<usize> {
    points.iter().position(|p| p.name == *name)
}

fn remove_point<'a>(points: &'a mut Vec<Point>, name: &String) -> Option<Point> {
    points
        .iter()
        .position(|p| p.name == *name)
        .map(|i| points.remove(i))
}

fn points_contains(points: &Vec<Point>, name: &String) -> bool {
    get_point(points, name).is_some()
}

fn evaluate_point(points: &Vec<Point>, name: &String) -> Option<(i32, i32)> {
    let point: &Point = get_point(points, name).unwrap();
    for direction in &point.directions {
        match direction {
            Direction::From(s, x, y) => {
                if let Some(Some((dx, dy))) = get_point(points, s).map(|p| p.location) {
                    return Some((x + dx, y + dy));
                }
            }
            Direction::Between(name1, name2) => {
                if let (Some(Some((x1, y1))), Some(Some((x2, y2)))) = (
                    get_point(points, name1).map(|p| p.location),
                    get_point(points, name2).map(|p| p.location),
                ) {
                    return Some(((x1 + x2) / 2, (y1 + y2) / 2));
                }
            }
            Direction::At(x, y) => {
                println!("I'm evaluating a point that has At()?");
                return Some((*x, *y));
            }
        }
    }
    None
}

fn evaluate_betweens(points: &mut Vec<Point>, unknowns: &mut Vec<String>) {
    let mut found: Vec<(usize, String, (i32, i32))> = Vec::new();
    for (idx, name) in unknowns.iter().enumerate() {
        if let Some((x, y)) = get_point(points, name).unwrap().location {
            for direction in &get_point(points, name).unwrap().directions {
                if let Direction::Between(name1, name2) = direction {
                    if get_point(points, name1).unwrap().location.is_none()
                        && let Some((x1, y1)) = get_point(points, name2).unwrap().location
                    {
                        // println!("Found {} - {} is between it and {}", name1, name, name2);
                        found.push((idx, name1.clone(), (x - (x1 - x), y - (y1 - y))));
                    }
                    if get_point(points, name2).unwrap().location.is_none()
                        && let Some((x1, y1)) = get_point(points, name1).unwrap().location
                    {
                        // println!("Found {} - {} is between it and {}", name2, name, name1);
                        found.push((idx, name2.clone(), (x - (x1 - x), y - (y1 - y))));
                    }
                }
            }
        }
    }
    for (idx, name, coords) in found.iter().rev() {
        get_mut_point(points, name).unwrap().location = Some(*coords);
        unknowns.remove(*idx);
    }
}

fn collapse_duplicates(points: &mut Vec<Point>) {
    let mut equal_pairs: Vec<(String, String)> = Vec::new();
    let mut equal_points: Vec<Vec<String>> = Vec::new();
    for point in points.iter_mut() {
        point.directions.sort();
        point.directions.dedup();
        for direction in &point.directions {
            match direction {
                Direction::From(other, x, y) => {
                    // Detect multiple instances of the same numbers in From
                    // Ex: [From("DPNJBN", -213, -30), From("TFPG", -213, -30)] }
                    for dir_cmp in &point.directions {
                        if let Direction::From(name_cmp, x_cmp, y_cmp) = dir_cmp
                            && other != name_cmp
                            && x == x_cmp
                            && y == y_cmp
                        {
                            equal_pairs.push((other.clone(), name_cmp.clone()));
                        }
                    }
                }
                Direction::Between(name1, name2) => {
                    // Detect multiple instances of the same name in Between
                    // [Between("FBWPPS", "WWQ"), Between("PRGV", "WWQ")]
                    for dir_cmp in &point.directions {
                        if let Direction::Between(name1_cmp, name2_cmp) = dir_cmp
                            && !(name1 == name1_cmp && name2 == name2_cmp)
                        {
                            // Not this entry
                            if name1 == name1_cmp {
                                equal_pairs.push((name2.clone(), name2_cmp.clone()));
                            }
                            if name1 == name2_cmp {
                                equal_pairs.push((name2.clone(), name1_cmp.clone()));
                            }
                            if name2 == name1_cmp {
                                equal_pairs.push((name1.clone(), name2_cmp.clone()));
                            }
                            if name2 == name2_cmp {
                                equal_pairs.push((name1.clone(), name1_cmp.clone()));
                            }
                        }
                    }
                }
                Direction::At(_, _) => {}
            }
        }
    }
    equal_pairs.sort();
    equal_pairs.dedup();

    // Merge all the lists of equal pairs
    'pair: for (p1, p2) in equal_pairs {
        // See if either of these pairs is already present in equal points
        for plist in &mut equal_points {
            if plist.contains(&p1) {
                if !plist.contains(&p2) {
                    plist.push(p2.clone());
                }
                continue 'pair;
            }
            if plist.contains(&p2) {
                if !plist.contains(&p1) {
                    plist.push(p1.clone());
                }
                continue 'pair;
            }
        }
        equal_points.push(vec![p1, p2]);
    }

    println!("{} equal sets: {:?}", equal_points.len(), equal_points);

    // Merge all sets into their first point
    for set in equal_points {
        // println!("\nSet: {:?}", set);
        let name = set[0].clone();
        let mut target = remove_point(points, &name).unwrap();
        for i in 1..set.len() {
            // println!("Removing {} from idx {} to merge onto {}", set[i], i, name);
            let mut point_to_merge = remove_point(points, &set[i]).unwrap();
            target.merge(&mut point_to_merge, true);

            // Find all references to this point and replace it
            for point in points.iter_mut() {
                for dir in &mut point.directions {
                    match dir {
                        Direction::At(_, _) => {} // Nothing
                        Direction::From(s, _, _) => {
                            if *s == point_to_merge.name {
                                *s = target.name.clone();
                            }
                        }
                        Direction::Between(s1, s2) => {
                            if *s1 == point_to_merge.name {
                                *s1 = target.name.clone();
                            }
                            if *s2 == point_to_merge.name {
                                *s2 = target.name.clone();
                            }
                        }
                    }
                }
            }
        }

        points.push(target);
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord)]
enum Direction {
    At(i32, i32),
    From(String, i32, i32),
    Between(String, String),
}

#[derive(Debug, Clone)]
struct Point {
    name: String,
    location: Option<(i32, i32)>,
    directions: Vec<Direction>,
}

impl Point {
    fn new(name: String, location: Option<(i32, i32)>, directions: Vec<Direction>) -> Self {
        Self {
            name,
            location,
            directions,
        }
    }

    // Merges directions and location from other into this point
    // Note: Removes directions from other. It should then be discarded.
    fn merge(&mut self, other: &mut Point, collapse: bool) {
        if self.name != other.name && !collapse {
            panic!("Can't merge {} and {}!", self.name, other.name);
        }

        self.directions.append(&mut other.directions);
        self.directions.sort();
        self.directions.dedup();

        if other.location.is_some() && self.location.is_none() {
            self.location = other.location;
        }
    }

    fn create_all_points(&self, points: &mut Vec<Point>) {
        for direction in &self.directions {
            match direction {
                Direction::At(_, _) => {} // No info to gain
                Direction::Between(name1, name2) => {
                    // Can't add any new directions for between points, but just mark that they exist
                    if !points_contains(points, name1) {
                        points.push(Point::new(name1.clone(), None, Vec::new()));
                    }
                    if !points_contains(points, name2) {
                        points.push(Point::new(name2.clone(), None, Vec::new()));
                    }
                }
                Direction::From(name, x, y) => {
                    let from_rev = Direction::From(self.name.clone(), -1 * x, -1 * y);
                    match get_mut_point(points, name) {
                        Some(point) => {
                            // The other point already exists! Insert the reverse of the from into that point
                            point.directions.push(from_rev);
                        }
                        None => {
                            // Add a new point with the From of this point
                            points.push(Point::new(name.clone(), None, vec![from_rev]));
                        }
                    }
                }
            }
        }
    }
}

impl From<&str> for Point {
    fn from(value: &str) -> Self {
        let mut split = value.split(' ');

        let name = split.next().unwrap();
        // Second split is always "is"
        split.next();

        let (location, direction) = match split.next().unwrap() {
            "at" => {
                // Next value is the point location, comma-separated
                let mut coord_split = split.next().unwrap().split(',');
                let x = i32::from_str_radix(coord_split.next().unwrap(), 10).unwrap();
                let y = i32::from_str_radix(coord_split.next().unwrap(), 10).unwrap();
                (Some((x, y)), Direction::At(x, y))
            }
            "between" => {
                // Get two names: __ and __
                let name1 = split.next().unwrap();
                // Discard "and"
                split.next();
                let name2 = split.next().unwrap();
                (
                    None,
                    Direction::Between(name1.to_string(), name2.to_string()),
                )
            }
            from_coord => {
                // This is a from coordinate! "x,y from Point"
                let mut coord_split = from_coord.split(',');
                let x = i32::from_str_radix(coord_split.next().unwrap(), 10).unwrap();
                let y = i32::from_str_radix(coord_split.next().unwrap(), 10).unwrap();
                // Discard "from"
                split.next();
                let from_name = split.next().unwrap();
                (None, Direction::From(from_name.to_string(), x, y))
            }
        };

        Self {
            name: name.to_string(),
            location,
            directions: vec![direction],
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::y2026::day7::Matrix;

    #[test]
    fn test_gauss_jordan() {
        let mut mat = Matrix(vec![
            vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10606.0],
            vec![-1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 17.0],
            vec![0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, -91.0],
            vec![0.0, -1.0, 0.0, 2.0, -1.0, 0.0, 0.0, 0.0],
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 10379.0],
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 9960.0],
            vec![0.0, 0.0, -1.0, 0.0, 0.0, -1.0, 2.0, 0.0],
        ]);

        mat._print();
        mat.gauss_jordan_elimination();
        println!("");
        mat._print();
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Matrix(Vec<Vec<f32>>);

impl Matrix {
    /// Returns the number of rows
    fn _rows(&self) -> usize {
        self.0.len()
    }

    /// Returns the number of columns
    fn cols(&self) -> usize {
        self.0[0].len()
    }

    /// Performs Gauss-Jordan elimination to reduce a matrix
    fn gauss_jordan_elimination(&mut self) {
        let rows = self.0.len();

        // Current index of the column which is being transformed into a 1
        let mut pivot_row: usize;
        let mut pivot_col: usize = 0;

        for r in 0..rows {
            // 1. Find the next available pivot column
            // Check each column for the presence of a nonzero value
            (pivot_row, pivot_col) = match self.next_available_pivot_column(r, pivot_col) {
                Some((row, col)) => (row, col),
                None => {
                    // Unable to find another pivot value. Ending
                    return;
                }
            };

            // 2. Swap a row with said column index present into the current row
            self.0.swap(r, pivot_row);
            // Now the row with the pivot column is at index r

            // 3. Scale the row so the pivot column entry is equal to 1
            Self::rescale_row(&mut self.0[r]);

            // 4. Add/Subtract this row from any following rows which also contain our pivot column
            self.subtract_out_pivot(r, pivot_col);

            self.rescale_and_subtract_first_n_rows(r);

            // println!("\nAfter row {}:", r);
            // self._print();
        }
    }

    /// Returns the row and column index of the next available pivot column
    /// beginning from the provided indices
    fn next_available_pivot_column(
        &self,
        start_row: usize,
        start_col: usize,
    ) -> Option<(usize, usize)> {
        let rows = self.0.len();
        let cols = self.0[0].len();

        // Last column is the result, do not count it
        for check_col in start_col..cols - 1 {
            for check_row in start_row..rows {
                if self.0[check_row][check_col] != 0.0 {
                    return Some((check_row, check_col));
                }
            }
        }

        None
    }

    /// Goes through the first so many rows and scales them
    /// so that the first nonzero value in that row is 1
    fn rescale_and_subtract_first_n_rows(&mut self, n: usize) {
        for r in 0..n {
            // Check if this row needs a rescale
            if let Some((pivot_col, val)) = Self::get_first_nonzero_value(&self.0[r])
                && val != 1.0
            {
                Self::rescale_row(&mut self.0[r]);
                self.subtract_out_pivot(r, pivot_col);
            };
        }
    }

    /// Rescales the row so that the first nonzero value is 1
    /// Row of all zeros is properly scaled
    fn rescale_row(row: &mut Vec<f32>) {
        // Skip for all 0s - this is properly scaled
        if let Some((_idx, scale_val)) = Self::get_first_nonzero_value(row) {
            row.iter_mut().for_each(|val| *val /= scale_val);
        }
    }

    /// Subtracts out a pivot column using the equation in the specified row
    fn subtract_out_pivot(&mut self, pivot_row: usize, pivot_col: usize) {
        let rows = self.0.len();
        let cols = self.0[0].len();

        // This row must be properly scaled
        assert_eq!(self.0[pivot_row][pivot_col], 1.0);

        for target_row in 0..rows {
            let pivot_val = self.0[target_row][pivot_col];
            // println!("Pivot val: {}", pivot_val);
            if target_row != pivot_row && pivot_val != 0.0 {
                for c in 0..cols {
                    self.0[target_row][c] -= pivot_val * self.0[pivot_row][c];
                }
            }
        }
    }

    /// Returns the first nonzero value in the list along with its index
    fn get_first_nonzero_value(row: &Vec<f32>) -> Option<(usize, f32)> {
        for (idx, &val) in row.iter().enumerate() {
            if val != 0.0 {
                return Some((idx, val));
            }
        }

        None
    }

    fn _print(&self) {
        // Get largest digit length
        let mut digits = 1;
        for row in &self.0 {
            for n in row {
                digits = digits.max(n.to_string().len());
            }
        }

        for row in &self.0 {
            for n in row {
                let len = n.to_string().len();
                print!("{}", n);
                for _ in 0..(digits - len + 1) {
                    print!(" ");
                }
            }
            println!("");
        }
    }

    fn write_to_file(&self, path: &String) -> std::io::Result<()> {
        let mut file = File::create(path)?;
        // Get largest digit length
        let mut digits = 1;
        for row in &self.0 {
            for n in row {
                digits = digits.max(n.to_string().len());
            }
        }

        for row in &self.0 {
            for (i, n) in row.iter().enumerate() {
                write!(file, "{}", n)?;
                if i != self.cols() - 1 {
                    write!(file, ",")?;
                }
            }
            writeln!(file, "")?;
        }

        Ok(())
    }
}

/// Returns the x and y matrices from the list of points
fn matrices_from_points(points: &Vec<Point>) -> (Matrix, Matrix) {
    let cols = points.len() + 1;
    let mut x_mat: Vec<Vec<f32>> = Vec::with_capacity(cols * 2);
    let mut y_mat: Vec<Vec<f32>> = Vec::with_capacity(cols * 2);
    // Make matrix rows out of the point
    for point in points {
        let idx = point_idx(points, &point.name);
        if let Some((x, y)) = point.location {
            // Make the row a simple direction
            let mut x_row: Vec<f32> = vec![0.0; cols];
            let mut y_row: Vec<f32> = vec![0.0; cols];
            x_row[idx] = 1.0;
            y_row[idx] = 1.0;
            x_row[cols - 1] = x as f32;
            y_row[cols - 1] = y as f32;
            x_mat.push(x_row);
            y_mat.push(y_row);
        }

        // Get all the info from the directions
        for dir in &point.directions {
            match dir {
                Direction::At(_, _) => {} // Covered above
                Direction::Between(name1, name2) => {
                    // point = 1/2*other1 + 1/2*other2
                    let idx1 = point_idx(points, &name1);
                    let idx2 = point_idx(points, &name2);
                    let mut x_row: Vec<f32> = vec![0.0; cols];
                    x_row[idx] = 1.0;
                    x_row[idx1] = -0.5;
                    x_row[idx2] = -0.5;
                    x_mat.push(x_row);
                    let mut y_row: Vec<f32> = vec![0.0; cols];
                    y_row[idx] = 1.0;
                    y_row[idx1] = -0.5;
                    y_row[idx2] = -0.5;
                    y_mat.push(y_row);
                }
                Direction::From(name, x, y) => {
                    let from_idx = point_idx(points, name);
                    let mut x_row: Vec<f32> = vec![0.0; cols];
                    x_row[idx] = 1.0;
                    x_row[from_idx] = -1.0;
                    x_row[cols - 1] = *x as f32;
                    x_mat.push(x_row);
                    let mut y_row: Vec<f32> = vec![0.0; cols];
                    y_row[idx] = 1.0;
                    y_row[from_idx] = -1.0;
                    y_row[cols - 1] = *y as f32;
                    y_mat.push(y_row);
                }
            }
        }
    }

    (Matrix(x_mat), Matrix(y_mat))
}

fn find_coord(
    points: &Vec<Point>,
    name: &String,
    x_mat: &Matrix,
    y_mat: &Matrix,
) -> Option<(f32, f32)> {
    let idx = point_idx(points, name);
    let cols = x_mat.cols();

    println!("Looking for {} at index {}", name, idx);

    // Look for any row that has a 1 in that column
    'row_check: for (_r, (x_row, y_row)) in x_mat.0.iter().zip(y_mat.0.iter()).enumerate() {
        if x_row[idx] != 0.0 {
            // println!("Row # {}", _r);
            // println!("X: {:?}", x_row);
            // println!("Y: {:?}", y_row);
            if x_row[idx] == 1.0 {
                for (i, (x, y)) in x_row.iter().zip(y_row).enumerate() {
                    if i != cols - 1 && i != idx && (*x != 0.0 || *y != 0.0) {
                        continue 'row_check;
                    }
                }
                return Some((x_row[cols - 1], y_row[cols - 1]));
            }
        }
    }

    None
}
