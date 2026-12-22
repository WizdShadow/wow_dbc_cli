use std::fs;
use std::io::{self, BufRead, BufReader};
use regex::Regex;
// поиск откуда брать значения: Количество записей * Размер записи в байтах + 20 (начало другово участка) = начало значения
fn main() {
    let mut path: String = String::new();
    println!("Введите путь к файлу: ");
    io::stdin().read_line(&mut path).unwrap();
    path = path.trim().to_string();
    let name_file = match  find_name_file (&path){
        Ok(name) => name,
        Err(err) => {
            println!("{}", err);
            return;
        }
    };
    let columns = match get_type_column(&name_file){
        Ok(columns) => columns,
        Err(err) => {
            println!("{}", err);
            return;
        }
    };
    let byt: Vec<u8> = fs::read(path).unwrap();

    print_info_file(&byt);

    let mut data: FileData = FileData{
        count_records: u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]),
        count_columns: u32::from_le_bytes([byt[8], byt[9], byt[10], byt[11]]),
        size_bytes: u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]),
        size_records_bytes: u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]) * u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]) + 20,
        current_for: 0,
    };
    for _ in 0..2{
        let offset = 20 + data.current_for * data.size_bytes;
        let mut start: u32 = offset;
        for val in columns.chars(){
            println!("Столбец: {}", val);
            if val.to_string() == "i"{
                let nubmer = for_bytes(&byt, &start);
                start += 4;
                println!("{}", nubmer);
            }
            else if val.to_string() == "s" {
                let text= get_text(&start, &byt, &data);
                start += 4;
                println!("{}", text);
            }
            else if val.to_string() == "l" {
                for v in 0..16{
                    if for_bytes(&byt, &start) != 0{
                        let text = get_text(&start, &byt, &data);
                        start += 4;
                        println!("{}", text);
                        continue;
                    }
                    start += 4;
                    println!("Пусто");
                    if v == 15{
                        let nubmer = for_bytes(&byt, &start);
                        start += 4;
                        println!("{}", nubmer);
                    }
                }
            }
            else{
                let nubmer = for_bytes(&byt, &start);
                start += 4;
                println!("{}", nubmer);
            }
    }
data.current_for +=1;
println!("------------------------------------------------------")
}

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

fn get_utf8_str(bytes: &u8) -> String {

    (*bytes as char).to_string()
}

fn get_text(start: &u32, byter: &Vec<u8>, data: &FileData) -> String {
    let mut text = String::new();
    let num = (data.count_records * data.size_bytes + 20 + for_bytes(&byter, &start)) as usize;
    for val in &byter[num..]{
        if *val == 0{
            break;
        }
        text.push_str(&get_utf8_str(val));
    }
    text

}

fn for_bytes(byter: &Vec<u8>, number: &u32) -> u32 {
    let o: usize = *number as usize;
    u32::from_le_bytes(byter[o..o + 4].try_into().unwrap())
}
struct FileData
{
    count_records: u32,
    count_columns: u32,
    size_bytes: u32,
    size_records_bytes: u32,
    current_for: u32,
}