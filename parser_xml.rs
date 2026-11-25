use quick_xml::events::Event;
use quick_xml::reader::Reader;

fn main(){
    let mut reader  = Reader::from_file("table_struct\\WotLK 3.3.5 (12340).xml").unwrap();
    let mut buf = Vec::new();
    loop{
        let event = reader.read_event_into(&mut buf).unwrap();
    match event {

            Event::Start(e) => 
            {
                let name = e.name().as_ref().to_string();
                println!("тег: {name}");
                for attr in e.attributes()
                {
                    let attr = attr.unwrap();

                    let key = attr.key.as_ref();
                    let value = attr.value.as_ref();
                    println!("      {}: {}",key, value);

                }
            }

            Event::End(e) => {let name = e.name().as_ref().to_string();
            println!("тег конец: {name}");}
            
            Event::Text(e) => {let name = e.as_ref().to_string();
            println!("тег: {name}");}

            Event::Eof => break,

            _ =>println!("test")
        }
    }
    
}