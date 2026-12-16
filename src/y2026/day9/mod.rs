pub(crate) fn solve_day9() {
    let input = include_str!("day9-input.txt");

    let mut pcb: Vec<Vec<char>> = pcb_from(input);

    // Fill PCB with everything we can deduce
    fill_pcb(&mut pcb);

    let print_time = calculate_pcb_print_time(&pcb);

    // Part 1: Print time of the PCB
    println!(
        "Print time of the {}x{} PCB: {} microseconds",
        pcb.len(),
        pcb[0].len(),
        print_time
    ); // 7959231106
}

const CONNECTS_UP: [char; 3] = ['|', 'L', 'J'];
const CONNECTS_DOWN: [char; 3] = ['|', 'F', '7'];
const CONNECTS_LEFT: [char; 3] = ['-', '7', 'J'];
const CONNECTS_RIGHT: [char; 3] = ['-', 'F', 'L'];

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

// TODO: add must_go_lrud functions to handle two connectors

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

#[cfg(test)]
mod tests {
    use crate::y2026::day9::{_print_pcb, calculate_pcb_print_time, fill_pcb, pcb_from};

    const TEST1: &str = "F..#..\n......\nF...F.\nL..7..\n......\n...#..";
    const FILLED1: &str = "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ";
    const TIME1: usize = 290521;

    const TEST2: &str = "...\n.#.\n...";
    const FILLED2: &str = "F-7\n|#|\nL-J";
    const TIME2: usize = 50104;

    const TEST3: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";
    const FILLED3: &str = "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J";
    const TIME3: usize = 1853455;

    #[test]
    fn test_fill_and_print_time() {
        let mut pcb1 = pcb_from(TEST1);
        let filled1 = pcb_from(FILLED1);
        fill_pcb(&mut pcb1);
        _print_pcb(&pcb1);
        println!("");
        _print_pcb(&filled1);
        assert_eq!(pcb1, filled1);
        assert_eq!(calculate_pcb_print_time(&pcb1), TIME1);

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
        fill_pcb(&mut pcb3);
        _print_pcb(&pcb3);
        println!("");
        _print_pcb(&filled3);
        assert_eq!(pcb3, filled3);
        assert_eq!(calculate_pcb_print_time(&pcb3), TIME3);
    }
}
