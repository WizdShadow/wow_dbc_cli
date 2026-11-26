use std::fs;
// поиск откуда брать значения: Количество записей * Размер записи в байтах + 20 (начало другово участка) = начало значения
fn main() {

    let byt = fs::read("Map.dbc").unwrap();
    print!("Формат файла: {}", String::from_utf8_lossy(&byt[0..3]));
    print!("\nКоличество записей: {}", u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]));
    print!("\nКоличество Столбцов: {}", u32::from_le_bytes([byt[8], byt[9], byt[10], byt[11]]));
    print!("\nРазмер записи в байтах: {}", u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]));
    print!("\nРазмер блока строк: {}", u32::from_le_bytes([byt[16], byt[17], byt[18], byt[19]]));

    let mut data: FileData = FileData{
        count_records: u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]),
        count_columns: u32::from_le_bytes([byt[8], byt[9], byt[10], byt[11]]),
        size_bytes: u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]),
        size_records_bytes: u32::from_le_bytes([byt[4], byt[5], byt[6], byt[7]]) * u32::from_le_bytes([byt[12], byt[13], byt[14], byt[15]]) + 20,
        current_for: 0,
    };

    print!("\n{}", data.size_records_bytes);
    for _ in 0..1{
        let offset = 20 + data.current_for * data.size_bytes;
        let start: u32 = data.size_records_bytes + for_bytes(&byt, offset);
        for j in 0..data.count_columns{
            let poss = start + j * 4;
        }

        print!("\n{}", get_text(&byt, &mut data));
        data.current_for +=1;
    }
    

}

fn get_utf8_str(bytes: &u8) -> String {

    (*bytes as char).to_string()
}

fn get_text(byter: &Vec<u8>, data: &mut FileData) -> String {
    let mut text: String = String::new();
    
    // print!("\n{}", start);
    for j in &byter[start as usize..]{
        if *j == 0{
            break;
        }
        text.push_str(&get_utf8_str(j));
    }
    text
}

fn for_bytes(byter: &Vec<u8>, number: u32) -> u32 {
    let o: usize = number as usize;
    u32::from_le_bytes(byter[o + 4..o + 8].try_into().unwrap())
}
struct FileData
{
    count_records: u32,
    count_columns: u32,
    size_bytes: u32,
    size_records_bytes: u32,
    current_for: u32,
}