use std::env;
use std::fs;

struct Args {
    ignore_case: bool,
    file_path: String,
    match_string: String
}

fn main() {
    let args : Args = extract_args(env::args().collect());
    let contents = fs::read_to_string(&args.file_path).expect("Could not find file");
    find_and_print(&contents, &args);

}

fn find_and_print(content: &str, args : &Args){
    for (i, line) in content.lines().enumerate(){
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

fn extract_args(args: Vec<String>) -> Args {
    let mut ignore_case = false;
    let mut file_path: String = String::new();
    let mut match_string: String = String::from(args.last().expect("Missing match string"));

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-i" => {
                ignore_case = true;
                i+=1;
            }
            "-f" => {
                if let Some(f) = args.get(i +1){
                    file_path = f.clone();
                    i+=2;
                } else {
                    panic!("Required to enter file name");
                }
            }
            _ => i += 1
        }
    }

    if ignore_case{
       match_string = match_string.to_lowercase();
    }

    if file_path.is_empty(){
        panic!("Require to enter a file name");
    }

    Args { ignore_case, file_path, match_string }
}
