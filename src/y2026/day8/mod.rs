pub(crate) fn solve_day8() {
    let input = include_str!("day8-input.txt");
    // let input = include_str!("day8-test.txt");
    let mut lines = input.lines();

    let seed_line = lines.next().unwrap();
    let start_line = lines.next().unwrap();
    let length_line = lines.next().unwrap();

    let seed = seed_line.split(' ').nth(1).unwrap();
    let start = usize::from_str_radix(start_line.split(' ').nth(2).unwrap(), 10).unwrap();
    let length = usize::from_str_radix(length_line.split(' ').nth(2).unwrap(), 10).unwrap();

    // Part 1: Decode the password given the seed and length
    let mut extended: String = seed.to_string();
    let mut step: usize = 0;

    while extended.len() < start + length {
        // println!("{}", extended);
        for i in (step..step + 1 + step).rev() {
            let c = extended.chars().nth(i).unwrap();
            extended.push(c);
            // println!("Push #{} to idx {} from idx {} -> {}", extended.len() - seed.len(), extended.len()-1, i, c);
        }

        step += 1;
    }

    // Test
    // abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc - mine
    // abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc - test

    // kjfvqbtpkfjqvftbqvkptbqjfkptbvqjfkpttfvqjfkpqbtfvqjfkkvqbtfvqjftpkvqbtfvqjqbtpkvqbtfvqfjqbtpkvqbtfvpkfjqbtpkvqbtfbtpkfjqbtpkvqbtqvbtpkfjqbtpkvqbfjqvbtpkfjqbtpkvqpkfjqvbtpkfjqbtpkvttpkfjqvbtpkfjqbtpkvfttpkfjqvbtpkfjqbtpjqvfttpkfjqvbtpkfjqbtkfjqvfttpkfjqvbtpkfjqbqpkfjqvfttpkfjqvbtpkfjqtbqpkfjqvfttpkfjqvbtpkfjvftbqpkfjqvfttpkfjqvbtpkfjqvftbqpkfjqvfttpkfjqvbtpkkfjqvftbqpkfjqvfttpkfjqvbtpvkkfjqvftbqpkfjqvfttpkfjqvbtbqvkkfjqvftbqpkfjqvfttpkfjqvbftbqvkkfjqvftbqpkfjqvfttpkfjqvqvftbqvkkfjqvftbqpkfjqvfttpkfjqfjqvftbqvkkfjqvftbqpkfjqvfttpkfjptfjqvftbqvkkfjqvftbqpkfjqvfttpkfvkptfjqvftbqvkkfjqvftbqpkfjqvfttpkbqvkptfjqvftbqvkkfjqvftbqpkfjqvfttpftbqvkptfjqvftbqvkkfjqvftbqpkfjqvfttqvftbqvkptfjqvftbqvkkfjqvftbqpkfjqvftqjqvftbqvkptfjqvftbqvkkfjqvftbqpkfjqvftbqjqvftbqvkptfjqvftbqvkkfjqvftbqpkfjqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqpkfjqqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqpkfjtbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqpkfvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqpkfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqpqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqtbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqvvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjqkpvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfjjfkpvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkfbqjfkpvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkkptbqjfkpvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqvkvkptbqjfkpvftbqvkptbqjfqvftbqvkptbqjqvftbqvkptfjqvftbqv
    println!("Extended: {}", extended);

    // Not vptpqbvpbtpqbbvp
    // tbqvkptbqjfqvftb it is
    let password = extended.get(start - 1..start - 1 + length).unwrap();
    println!("Password: {}", password);

    // Part 2: Password start is actually 100000000000000 more
    let start2 = start + 100000000000000;

    // Test algorithm on above password
    let test_password = find_long_start_password(&seed, start, length, seed.len());
    if &test_password == password {
        println!("Phew, the algorithm works");
    }

    // Find actual long start password
    let password = find_long_start_password(&extended, start2, length, seed.len());
    println!("Long extended password: {}", password);
}

/// Find the password from long-extended strings
/// You can map each index to the index it was picked from with triangles, offset by the seed length
///
/// Chars beyond the seed length: each row ends in n(n+1)/2
/// 1:  1                   Idx     5
/// 2:  2  3                with    6  7
/// 3:  4  5  6             seed    8  9  10
/// 4: *7  8  9  10         len    *11 12 13 14
/// 5:  11 12 13 14 15      5:      15 16 17 18 19
/// 6:  16 17 18 19^20 21           20 21 22 23^24 25
///
/// Those extended string extra chars above map to these absolute indices of the extended string
/// 1:  0
/// 2:  2  1
/// 3:  4  3  2
/// 4: *6  5  4  3
/// 5:  8  7  6  5  4
/// 6:  10 9  8  7 ^6  5 ...
///
/// For our test example: find character number 12*
/// Character 12 is at index 11
/// Remember the seed 'abcde' was length 5, so idx 11 is the 7th one appended
/// 7 is on the 4th row, 1st place
/// That maps to absolute index 6
/// 01234|56789ABCDEF...
/// abcde|acbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
///        *    *            ^
/// One more: character number 25^ at index 24 is 20 beyond the length maps to index 6
/// Oh wow it happened to map to the same number lol
fn find_long_start_password(
    extended: &str,
    start: usize,
    length: usize,
    seed_len: usize,
) -> String {
    let mut password = String::with_capacity(length);

    for i in start - 1..start - 1 + length {
        let mut idx = i;
        while extended.chars().nth(idx).is_none() {
            let smaller = map_final_idx_to_source_index(idx, seed_len);
            println!("Idx {} maps down to idx {}", idx, smaller);
            idx = smaller;
        }
        password.push(extended.chars().nth(idx).unwrap());
    }

    password
}

/// Example from comments:       24            5                   6
fn map_final_idx_to_source_index(idx: usize, seed_len: usize) -> usize {
    let dist_from_seed = idx - seed_len + 1; // 20

    // Get the n(n+1)/2 row number this index falls into:
    // Solve for n: dist = n(n+1)/2
    //  6                    5.824                                  5
    let n: usize = ((2.0 * dist_from_seed as f64).sqrt() - 0.5) as usize + 1;
    //  21
    let row_end = n * (n + 1) / 2;

    // Chars beyond seed length row:   16 17 18 19 20 21
    // Map to extended string idx row: 10 9  8  7 ^6  5
    // 5          21        20
    (n - 1) + (row_end - dist_from_seed)
}

#[cfg(test)]
mod tests {
    use crate::y2026::day8::map_final_idx_to_source_index;

    #[test]

    fn test_idx_map() {
        assert_eq!(map_final_idx_to_source_index(24, 5), 6);
        assert_eq!(map_final_idx_to_source_index(11, 5), 6);
        assert_eq!(map_final_idx_to_source_index(33, 5), 14);
        assert_eq!(map_final_idx_to_source_index(41, 5), 16);
    }
}
