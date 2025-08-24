use std::env;
use std::fs;

struct Args {
    ignore_case: bool,
    file_path: String,
    match_string: String
}

fn main() {
    let args : Args = extract_args(env::args().collect());
    let contents = fs::read_to_string(args.file_path).expect("Could not find file");
    
    for (i, line) in contents.lines().enumerate(){
        let found = if args.ignore_case {
            line.to_lowercase().contains(&args.match_string)
        } else {
            line.contains(&args.match_string)
        };

        if found{
            println!("{}: {}", i + 1, line);
        }
    }

}

// Function to extract and order the args, will return a struct of extracted args
// chose to pass ownership of the arg vector as we dont need args once extracted so they can be dropped
fn extract_args(args: Vec<String>) -> Args {
    let mut ignore_case = false;
    let mut file_name: String = String::from("");
    let mut match_string: String = String::from(args.last().expect("Missing match string"));
    
    for (i,line) in args.iter().enumerate(){
        if line == "-i"{
            ignore_case = true;
            continue;
        }
        if line == "-f"{
            file_name = String::from(&args[i+1]);
        }
    }

    if ignore_case{
       match_string = match_string.to_lowercase();
    }

    Args { ignore_case: ignore_case, file_path: file_name, match_string: match_string }
}
