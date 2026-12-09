use std::{fs::File};
use std::io::{BufReader, BufRead};
use regex::Regex;

fn main(){
    let name_file: String = String::from("Map.dbc");
    let file: File = File::open("table_struct\\text.txt").unwrap();
    let reader = BufReader::new(file);
    let re = Regex::new(&name_file).unwrap();
    for (index, line) in reader.lines().enumerate(){
        let line = line.unwrap();
        if let Some(text) = re.captures(&line){
            println!("{}, {}", &text[0], index);
            let text2 = line.replace(&format!("{}: ", name_file), "");
            println!("{}", text2);
        }
        
    }
}