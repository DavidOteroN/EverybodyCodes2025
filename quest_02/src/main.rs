use clap::Parser;
use quest_02::Complex;
use regex::Regex;

/// Everybody Codes 2025 - Quest 2.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Input to the puzzle, of the form '[X,Y]', where X and Y are two integers..
    input: String,

    /// [ all | 1 | 2 | 3 ] Part of the quest to run.
    #[arg(short, long, default_value_t = String::from("all"))]
    part: String,
}

fn main() {
    let args = Cli::parse();

    let x = parse_input(args.input);
    println!("input = {:?}", x);

    match &args.part[..] {
        "all" => {
            run_part_1(&x);
            run_part_2(&x);
            run_part_3(&x);
        }
        "1" => run_part_1(&x),
        "2" => run_part_2(&x),
        "3" => run_part_3(&x),
        _ => panic!("Value for argument 'part' must be [ all | 1 | 2 | 3 ]."),
    }
}

fn parse_input(input: String) -> Complex {
    let re = Regex::new(r"(?:[A-Za-z]\s*=\s*)?\[\s*(\-?\d+)\s*,\s*(-?\d+)\s*\]").unwrap();
    let Some(caps) = re.captures(&input[..]) else {
        panic!("Input did not match expected pattern..")
    };
    let x: &i64 = &caps[1].parse::<i64>().unwrap();
    let y: &i64 = &caps[2].parse::<i64>().unwrap();
    Complex(*x, *y)
}

fn run_part_1(x: &Complex) {
    println!("Running Part 1 ...");

    // Problem statement:
    // Set result to [0, 0];
    // Run 3 cicles:
    //   result = result / [10, 10];
    //   result = result + input;

    let mut r = Complex(0, 0);
    for _ in 0..3 {
        r = &r * &r;
        r = &r / &Complex(10, 10);
        r = &r + x;
    }
    println!("\tResult = [{},{}]", r.0, r.1);
}

fn run_part_2(x: &Complex) {
    println!("Running Part 2 ...");
    const ROWS: u32 = 101;
    const COLS: u32 = 101;
    const STEP: u32 = 10;
    const ITER: u32 = 100;
    const LIMIT: u32 = 1_000_000;

    // The input to this function is the starting point on a grid, expressed as a Complex. For each
    // row and column in the grid, compute 100 cycles as follows:
    // set result = [0, 0];
    // Run 100 cycles:
    //   result = result * result;
    //   result = result / [100000, 100000];
    //   result = result + coordinates;
    // Note that coordinates increae by STEP for every chnge of row or column.
    let mut count: u32 = 0;
    for u in 0..ROWS {
        for v in 0..COLS {
            let row = x.0 + ((u * STEP) as i64);
            let col = x.1 + ((v * STEP) as i64);
            let mut r = Complex(0, 0);
            let mut filled = 1u32;
            for _ in 0..ITER {
                r = &r * &r;
                r = &r / &Complex(100000, 100000);
                r = &r + &Complex(row, col);

                if (r.0.abs() > LIMIT as i64) || (r.1.abs() > LIMIT as i64) {
                    filled = 0;
                    break;
                }
            }
            count += filled;
        }
    }
    println!("\tCount = {}", count);
}

fn run_part_3(x: &Complex) {
    println!("Running Part 3 ...");
    const ROWS: u32 = 1001;
    const COLS: u32 = 1001;
    const STEP: u32 = 1;
    const ITER: u32 = 100;
    const LIMIT: u32 = 1_000_000;

    // The input to this function is the starting point on a grid, expressed as a Complex. For each
    // row and column in the grid, compute 100 cycles as follows:
    // set result = [0, 0];
    // Run 100 cycles:
    //   result = result * result;
    //   result = result / [100000, 100000];
    //   result = result + coordinates;
    // Note that coordinates increae by STEP for every chnge of row or column.
    let mut count: u32 = 0;
    for u in 0..ROWS {
        for v in 0..COLS {
            let row = x.0 + ((u * STEP) as i64);
            let col = x.1 + ((v * STEP) as i64);
            let mut r = Complex(0, 0);
            let mut filled = 1u32;
            for _ in 0..ITER {
                r = &r * &r;
                r = &r / &Complex(100000, 100000);
                r = &r + &Complex(row, col);

                if (r.0.abs() > LIMIT as i64) || (r.1.abs() > LIMIT as i64) {
                    filled = 0;
                    break;
                }
            }
            count += filled;
        }
    }
    println!("\tCount = {}", count);
}
