use std::fs;
use std::io::{self, BufRead, BufReader};
use regex::Regex;
// поиск откуда брать значения: Количество записей * Размер записи в байтах + 20 (начало другово участка) = начало значения
fn main() {
    let mut path: String = String::new();
    println!("Введите путь к файлу: ");
    io::stdin().read_line(&mut path).unwrap();
    path = path.trim().to_string();
    println!("{:?}", path);
    let name_file = match  find_name_file (&path){
        Ok(name) => name,
        Err(err) => {
            println!("{}", err);
            return;
        }
    };
    let _columns = match get_type_column(&name_file){
        Ok(columns) => columns,
        Err(err) => {
            println!("{}", err);
            return;
        }
    };
    let byt = fs::read(path).unwrap();

    print_info_file(&byt);

    // let mut data: FileData = FileData{
    //     count_records: u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]),
    //     count_columns: u32::from_le_bytes([byt[8], byt[9], byt[10], byt[11]]),
    //     size_bytes: u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]),
    //     size_records_bytes: u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]) * u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]) + 20,
    //     current_for: 0,
    // };
    print!("\nНазвание файла: {}", name_file);
    print!("\nТипы столбцов: {}", _columns);

    // print!("\n{}", data.size_records_bytes);
    // for _ in 0..1{
    //     let offset = 20 + data.current_for * data.size_bytes;
    //     let start: u32 = data.size_records_bytes + for_bytes(&byt, offset);
    //     for j in 0..data.count_columns{
    //         let pos = start + j * 4;
    //     }

    //     print!("\n{}", get_text(&byt, &mut data));
    //     data.current_for +=1;
    // }

}

fn print_info_file(byter: &Vec<u8>) -> () {
    print!("Формат файла: {}", String::from_utf8_lossy(&byter[0..3]));
    print!("\nКоличество записей: {}", u32::from_le_bytes([byter[4], byter[5], byter[6], byter[7]]));
    print!("\nКоличество Столбцов: {}", u32::from_le_bytes([byter[8], byter[9], byter[10], byter[11]]));
    print!("\nРазмер записи в байтах: {}", u32::from_le_bytes([byter[12], byter[13], byter[14], byter[15]]));
    print!("\nРазмер блока строк: {}", u32::from_le_bytes([byter[16], byter[17], byter[18], byter[19]]));
}

fn find_name_file(path: &str) -> Result<String, String> {
    let re = Regex::new(r"[\w]+\.dbc").unwrap();
    if let Some(caps) = re.captures(&path){
        return Ok(caps[0].to_string())
    }
    Err("File not found".into())
}

fn get_type_column(name: &str) -> Result<String, String>{
    let file: fs::File = fs::File::open("table_struct\\text.txt").unwrap();
    let reader = BufReader::new(file);
    let re = Regex::new(&name).unwrap();
    for line in reader.lines(){
        let line = line.unwrap();
        if let Some(_text) = re.captures(&line){
            let text2 = line.replace(&format!("{}: ", name), "");
            return Ok(text2);
        }
    }
    Err("Column type not found".into())
}

// fn get_utf8_str(bytes: &u8) -> String {

//     (*bytes as char).to_string()
// }

// fn get_text(byter: &Vec<u8>, data: &mut FileData) -> String {
//     let mut text: String = String::new();
    
//     // print!("\n{}", start);
//     for j in &byter[start as usize..]{
//         if *j == 0{
//             break;
//         }
//         text.push_str(&get_utf8_str(j));
//     }
//     text
// }

// fn for_bytes(byter: &Vec<u8>, number: u32) -> u32 {
//     let o: usize = number as usize;
//     u32::from_le_bytes(byter[o + 4..o + 8].try_into().unwrap())
// }
// struct FileData
// {
//     count_records: u32,
//     count_columns: u32,
//     size_bytes: u32,
//     size_records_bytes: u32,
//     current_for: u32,
// }