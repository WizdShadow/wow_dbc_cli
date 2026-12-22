use std::fs;
use std::io;
    
pub fn is_file(path: &str)-> Result<Vec<u8>, String>{
    let byte = match open_file(&path){
        Ok(b) => b,
        Err(_)=> return Err("Нет такого файла".to_string())
    };
    if !byte.starts_with(b"WDBC"){
        return  Err("No vallid file".to_string());
    }
    Ok(byte)

}

pub fn open_file(path: &str) -> io::Result<Vec<u8>>{
    let byte = fs::read(path)?;
    Ok(byte)
}