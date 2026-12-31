use crate::y2026::day11::Operation::{AccAddX, XSubAcc};

pub(crate) fn solve_day11() {
    let input = include_str!("day11-input.txt");
    // let input = include_str!("day11-test.txt");

    // Part 1: Run the accumulator program to find the ID
    let instructions = parse_instruction(input);

    let mut acc: i64 = 2026;

    run_instructions(&instructions, &mut acc);

    println!("Final accumulator: {}", acc);
}

fn run_instructions(instructions: &Vec<Instruction>, acc: &mut i64) {
    for inst in instructions {
        *acc = inst.apply(*acc);
    }
}

enum Operation {
    AccAddX(i64),
    XSubAcc(i64),
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::AccAddX(x) => acc + *x,
            Operation::XSubAcc(x) => *x - acc,
        }
    }
}

enum Condition {
    Always,
    AccGreater(i64),
    AccLess(i64),
}

impl Condition {
    fn eval(&self, acc: i64) -> bool {
        match self {
            Condition::Always => true,
            Condition::AccGreater(y) => acc > *y,
            Condition::AccLess(y) => acc < *y,
        }
    }
}

struct Instruction {
    op: Operation,
    condition: Condition,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if self.condition.eval(acc) {
            self.op.apply(acc)
        } else {
            acc
        }
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        // acc = X - acc
        // acc = acc + X if acc < Y
        let split: Vec<&str> = value.split(' ').collect();
        let op = match split[3] {
            "+" => AccAddX(i64::from_str_radix(split[4], 10).unwrap()),
            "-" => XSubAcc(i64::from_str_radix(split[2], 10).unwrap()),
            _ => {
                panic!("Unexpected input! {}", value);
            }
        };

        let condition = match split.get(7) {
            None => Condition::Always,
            Some(&">") => Condition::AccGreater(i64::from_str_radix(split[8], 10).unwrap()),
            Some(&"<") => Condition::AccLess(i64::from_str_radix(split[8], 10).unwrap()),
            _ => {
                panic!("Unexpected input! {}", value);
            }
        };

        Self { op, condition }
    }
}

fn parse_instruction(input: &str) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for line in input.lines() {
        instructions.push(Instruction::from(line.trim()));
    }

    instructions
}
