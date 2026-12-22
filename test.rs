    use std::fs;

    fn main(){
        let path = String::from("Map.dbc");
        let byter = fs::read(path).unwrap();
        let  info = String::from_utf8(byter[0..4].to_vec()).unwrap();
        println!("{:?}", info);

    }