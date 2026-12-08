use std::collections::HashMap;

pub(crate) fn solve_day7() {
    // Get puzzle input: instructions to find the SHOVEL
    let input = include_str!("day7-input.txt");
    // let input = include_str!("day7-test.txt");
    let lines = input.lines();

    let mut map: HashMap<String, Point> = HashMap::new();
    let mut unknowns: Vec<String> = Vec::new();

    // Fill in map of points' directions
    for line in lines {
        let point = Point::from(line);
        if point.location == None {
            // Unknowns for non-At directions
            unknowns.push(point.name.clone());
        }
        if map.contains_key(&point.name) {
            println!(
                "{} is a duplicate! Existing location: {:?}",
                point.name,
                map.get(&point.name)
            );
            if let Some(i) = unknowns.iter().position(|p| p == &point.name) {
                unknowns.remove(i);
            }
        }
        map.insert(point.name.clone(), point);
    }

    println!("{:?}", map);

    // Loop through all remaining unknowns until each point is determined
    let mut i = 0;
    let mut prev_count = unknowns.len();
    while !unknowns.is_empty() {
        i += 1;
        println!("Loop {}: {} unknowns", i, unknowns.len());
        let mut new_unknowns: Vec<String> = Vec::with_capacity(unknowns.len());
        for name in unknowns {
            let location = evaluate_point(&map, &name);
            if location.is_some() {
                map.get_mut(&name).unwrap().location = location;
            } else {
                new_unknowns.push(name);
            }
        }
        unknowns = new_unknowns;
        if unknowns.len() == prev_count {
            println!("Two loops in a row had {} unknowns!", prev_count);
            break;
        }
        prev_count = unknowns.len();
    }

    // Part 1: Find the shovel!
    let shovel = map.get(&"SHOVEL".to_string()).unwrap();
    println!("Found the shovel! {:?}", shovel); // 17193,13857
}

fn evaluate_point(points: &HashMap<String, Point>, name: &String) -> Option<(i32, i32)> {
    let point: &Point = points.get(name).unwrap();
    match &point.direction {
        Direction::From(s, x, y) => {
            if let Some(Some((dx, dy))) = points.get(s).map(|p| p.location) {
                Some((x + dx, y + dy))
            } else {
                None
            }
        }
        Direction::Between(name1, name2) => {
            if let (Some(Some((x1, y1))), Some(Some((x2, y2)))) = (
                points.get(name1).map(|p| p.location),
                points.get(name2).map(|p| p.location),
            ) {
                Some(((x1 + x2) / 2, (y1 + y2) / 2))
            } else {
                None
            }
        }
        Direction::At(x, y) => {
            panic!(
                "{} with direction At({}, {}) should never be unknown!",
                name, x, y
            );
        }
    }
}

#[derive(Debug, Clone)]
enum Direction {
    At(i32, i32),
    From(String, i32, i32),
    Between(String, String),
}

#[derive(Debug, Clone)]
struct Point {
    name: String,
    location: Option<(i32, i32)>,
    direction: Direction,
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
            direction,
        }
    }
}
