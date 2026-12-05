pub(crate) fn solve_day5() {
    // Get input: All the buttons on the fancy microwave
    // [2] [*6] [0->9] [/2] [5] [1->9] [oct] [bksp] [*7]
    let input = include_str!("day5-input.txt").trim();
    // let input = include_str!("day5-test.txt").trim();

    // Get buttons from the text
    let button_text = input.split(' ');
    let mut buttons: Vec<Button> = Vec::new();
    for button in button_text {
        buttons.push(Button::from(button.to_string()));
    }

    // Part 1: Find out all the numbers you can make with these buttons
    let sum = sum_of_nums_with_3_presses(&buttons);
    println!("Sum of reachable numbers: {}", sum); // 19034

    // Part 2: Sum of all four digit numbers that can be made with these buttons
    // This fancy microwave can't do more than 4 digits
    let sum_4digit = sum_of_all_4_digit_numbers(&buttons);
    println!("Sum of all 4 digit numbers: {}", sum_4digit); // 41401153
}

fn sum_of_all_4_digit_numbers(buttons: &Vec<Button>) -> usize {
    let mut nums: [Option<usize>; 10000] = [None; 10000];
    // Initial state: microwave set to 0
    nums[0] = Some(0);

    // Keep applying new button presses until no new numbers are added
    let mut new: bool = true;
    let mut p = 0;
    while new {
        new = false;
        for test in 0..nums.len() {
            if let Some(press_num) = nums[test]
                && p == press_num
            {
                // Check all the buttons from this location
                for btn in buttons {
                    let val = btn.apply(test);
                    if val < 10000 // 4-digit only!
                        && let None = nums[val]
                    {
                        new = true;
                        nums[val] = Some(p + 1);
                    }
                }
            }
        }
        p += 1;
    }

    // Add up all the nums
    let mut sum = 0;
    for n in 0..nums.len() {
        if let Some(_) = nums[n] {
            sum += n;
        }
    }
    sum
}

fn sum_of_nums_with_3_presses(buttons: &Vec<Button>) -> usize {
    let mut nums: [Option<usize>; 1000] = [None; 1000];

    // Initial state: microwave set to 0
    nums[0] = Some(0);

    // Loop through all the presses, operating on all new numbers
    for p in 0..3 {
        for test in 0..nums.len() {
            if let Some(press_num) = nums[test]
                && p == press_num
            {
                // Check all the buttons from this location
                for btn in buttons {
                    let val = btn.apply(test);
                    if let None = nums[val] {
                        nums[val] = Some(p + 1);
                    }
                }
            }
        }
    }

    // Add up all the nums
    let mut sum = 0;
    for n in 0..nums.len() {
        if let Some(_) = nums[n] {
            sum += n;
        }
    }
    sum
}

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, cur: usize) -> usize {
        match self {
            Button::Append(n) => cur * 10 + n,
            Button::Multiply(n) => cur * n,
            Button::Divide(n) => cur / n,
            Button::Replace(from, to) => replace_digit(cur, *from, *to),
            Button::Octal => octal(cur),
            Button::Backspace => cur / 10,
        }
    }
}

impl From<String> for Button {
    fn from(value: String) -> Self {
        let btn = value.strip_circumfix("[", "]").unwrap();
        if btn == "oct" {
            return Button::Octal;
        }

        if btn == "bksp" {
            return Button::Backspace;
        }

        if btn.chars().nth(0).unwrap() == '*' {
            return Button::Multiply(
                usize::from_str_radix(btn.split('*').nth(1).unwrap(), 10).unwrap(),
            );
        }

        if btn.chars().nth(0).unwrap() == '/' {
            return Button::Divide(
                usize::from_str_radix(btn.split('/').nth(1).unwrap(), 10).unwrap(),
            );
        }

        if btn.contains("->") {
            let mut replace_split = btn.split("->");
            return Button::Replace(
                usize::from_str_radix(replace_split.next().unwrap(), 10).unwrap(),
                usize::from_str_radix(replace_split.next().unwrap(), 10).unwrap(),
            );
        }

        Button::Append(usize::from_str_radix(btn, 10).unwrap())
    }
}

// Replace all base-10 occurrences of the "from" digit with "to"
fn replace_digit(cur: usize, from: usize, to: usize) -> usize {
    let cur_str = cur.to_string();
    let mut out = String::with_capacity(cur_str.len());
    let from_ch = from.to_string();
    for c in cur_str.chars() {
        if c.to_string() == from_ch {
            out.push_str(&to.to_string());
        } else {
            out.push(c);
        }
    }

    usize::from_str_radix(&out, 10).unwrap()
}

// Returns the base-10 interpreted octal representation of the input
fn octal(mut cur: usize) -> usize {
    if cur == 0 {
        return 0;
    }
    let mut octal_str = String::new();
    // println!("Octal of: {}", cur);

    // Convert to octal digits
    // Find out how many digits you need
    let mut oct_digit_count: u32 = 0;
    while 8usize.pow(oct_digit_count) <= cur {
        oct_digit_count += 1;
    }

    // println!("Digits: {}", oct_digit_count);

    // Find octal digits
    for i in (0..oct_digit_count).rev() {
        let base = 8usize.pow(i);
        let digit = cur / base;
        octal_str.push_str(&digit.to_string());
        cur = cur - digit * base;
    }

    // println!("Octal result: {}\n", octal_str);
    usize::from_str_radix(&octal_str, 10).unwrap()
}

#[cfg(test)]
mod tests {
    use crate::y2026::day5::{octal, replace_digit};

    #[test]
    fn test_octal() {
        assert_eq!(octal(8), 10);
        assert_eq!(octal(1), 1);
        assert_eq!(octal(123), 173);
        assert_eq!(octal(173), 255);
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace_digit(123, 1, 2), 223);
        assert_eq!(replace_digit(0, 1, 2), 0);
        assert_eq!(replace_digit(101, 1, 8), 808);
    }
}
