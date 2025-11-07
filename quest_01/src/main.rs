use clap::Parser;

#[derive(Parser)]
struct Cli {
    /// Path to text file containing the input to the task.
    path: std::path::PathBuf,
}

fn main() {
    let args = Cli::parse();

    let content = std::fs::read_to_string(&args.path)
        .unwrap_or_else(|_| panic!("Cannot read file {}.", args.path.display()));

    // First line contains a list of comma-separated names.
    // Second line is blank.
    // Third line contains a list of comma-separated instructions.
    let lines: Vec<&str> = content.split('\n').collect();
    let names: Vec<&str> = lines[0].split(',').collect();
    let instructions: Vec<&str> = lines[2].split(',').collect();

    // Part 1: Instructions saturate on both ends of the 'names' array.
    let mut pointer: usize = 0;
    for inst in &instructions {
        // Instructions take the form of "l" or "R" followed by a number.
        match inst.chars().collect::<Vec<char>>()[..] {
            ['L', rest] => {
                let n = rest.to_string().parse::<usize>().unwrap();
                pointer = if n < pointer { pointer - n } else { 0 };
            }
            ['R', rest] => {
                let n = rest.to_string().parse::<usize>().unwrap();
                pointer = if n + pointer < names.len() - 1usize {
                    pointer + n
                } else {
                    names.len() - 1usize
                };
            }
            [..] => (),
        }
    }
    println!("PART 1: The name is {}", &names[pointer]);

    // Part 2: instructions loop connecting the first element to the last.
    pointer = 0;
    for inst in &instructions {
        let dir = &inst[0..1];
        let num = &inst[1..].to_string().parse::<usize>().unwrap();
        let n = *num % names.len();
        // Instructions take the form of "l" or "R" followed by a number.
        match dir {
            "L" => {
                pointer = if n <= pointer {
                    pointer - n
                } else {
                    pointer + names.len() - n
                };
            }
            "R" => {
                pointer = if n + pointer <= names.len() - 1usize {
                    pointer + n
                } else {
                    pointer + n - names.len()
                };
            }
            _ => (),
        }
    }
    println!("PART 2: The name is {}", &names[pointer]);

    // Part 3: instructions loop like in part 2, but the element pointet to by the instruction
    // swaps places with the one at index 0.
    pointer = 0;
    let mut names_temp = names.clone();
    for inst in &instructions {
        let dir = &inst[0..1];
        let num = &inst[1..].to_string().parse::<usize>().unwrap();
        let n = *num % names_temp.len();
        // Instructions take the form of "l" or "R" followed by a number.
        match dir {
            "L" => {
                pointer = names.len() - n;
            }
            "R" => {
                pointer = n;
            }
            _ => (),
        }
        names_temp.swap(0, pointer);
    }
    println!("PART 3: The name is {}", names_temp[0]);
}
