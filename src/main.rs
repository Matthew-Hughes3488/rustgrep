use std::env;
use std::fs;

fn main() {
    let args : Vec<String> = env::args().collect();
    let file_path : &String = &args[1];
    let match_string : &String = &args[2];
    let contents = fs::read_to_string(file_path).expect("Could not find file");
    for (i, line) in contents.lines().enumerate(){
        if line.contains(match_string){
            println!("{}: {}", i, line);
        }
    }
}
