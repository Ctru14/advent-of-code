pub(crate) fn solve_day4() {
    // Get input: list of bar codes with some colors illegible
    let input = include_str!("day4-input.txt");

    // Part 1: Count the total number of instructions needed to print out
    // the list of bar codes
    // ?s can be printed as any color
    // The instructions repeat
    let mut count = 0;
    for code in input.lines() {
        count += get_barcode_length(code.trim());
    }
    // 17711 is too high
    println!("The printer needs {} total instructions", count);

    // Part 2: Actually, this is a giant barcode, remove newlines and count
    let mut big_barcode = String::with_capacity(input.len());
    for line in input.lines() {
        big_barcode.push_str(line.trim());
    }
    let big_barcode_count = get_barcode_length(&big_barcode);
    println!(
        "One large bar code needs {} instructions to print",
        big_barcode_count
    );
}

fn get_barcode_length(code: &str) -> usize {
    let len = code.len();

    // Work our way up from 1 and see the lowest posible sequence that works
    'len_test: for n in 1..len {
        // Initialize test vec with empty values
        let mut test: Vec<Option<char>> = Vec::with_capacity(n);
        for _ in 0..n {
            test.push(None);
        }

        for (i, c) in code.char_indices() {
            if let Some(cur) = test[i % n]
                && cur != c
                && c != '?'
            {
                // println!("{}: {}[{}] ({}) collided at {:?}[{}] ({:?})", n, code, i, c, test, i % n, test[i % n]);
                continue 'len_test;
            }

            if c != '?' {
                test[i % n] = Some(c);
            }
        }

        // println!("Case: {} needs {} instructions", code, n);
        return n;
    }

    // println!("Case: {} needs all {} instructions", code, len);
    len
}

#[cfg(test)]
mod tests {
    use crate::y2026::day4::get_barcode_length;

    const CASES: [(&str, usize); 7] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
        (
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
            16,
        ),
    ];

    #[test]
    fn test_barcode_length() {
        for (case, ans) in CASES {
            assert_eq!(get_barcode_length(case), ans);
        }
    }
}
