use std::env;

mod y2025;
mod y2026;

fn print_usage() {
    println!("Usage: advent-of-code <YYYY> <DD>");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        print_usage();
        return;
    }

    match &args[1] {
        y if y == "2025" => match &args[2] {
            d if d == "1" => y2025::day1::solve_day1(),
            d if d == "2" => y2025::day2::solve_day2(),
            d if d == "3" => y2025::day3::solve_day3(),
            d if d == "4" => y2025::day4::solve_day4(),
            d if d == "5" => y2025::day5::solve_day5(),
            d if d == "6" => y2025::day6::solve_day6(),
            d if d == "7" => y2025::day7::solve_day7(),
            d if d == "8" => y2025::day8::solve_day8(),
            d if d == "9" => y2025::day9::solve_day9(),
            d if d == "10" => y2025::day10::solve_day10(),
            d if d == "11" => y2025::day11::solve_day11(),
            d if d == "12" => y2025::day12::solve_day12(),
            _ => {
                print_usage();
            }
        },
        y if y == "2026" => match &args[2] {
            d if d == "1" => y2026::day1::solve_day1(),
            d if d == "2" => y2026::day2::solve_day2(),
            d if d == "3" => y2026::day3::solve_day3(),
            d if d == "4" => y2026::day4::solve_day4(),
            d if d == "5" => y2026::day5::solve_day5(),
            d if d == "6" => y2026::day6::solve_day6(),
            d if d == "7" => y2026::day7::solve_day7(),
            d if d == "8" => y2026::day8::solve_day8(),
            d if d == "9" => y2026::day9::solve_day9(),
            d if d == "10" => y2026::day10::solve_day10(),
            d if d == "11" => y2026::day11::solve_day11(),
            _ => {
                print_usage();
            }
        },
        _ => {
            print_usage();
        }
    }
}
