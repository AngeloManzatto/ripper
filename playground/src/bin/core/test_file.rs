//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::{collections::HashMap, fs};
use serde_json::Value;
use serde::Deserialize;

use ripper::ripper::core::file::read_json;

#[derive(Debug, Deserialize, PartialEq)]
struct JsonTest {
    name: String,
    age: i32,
    #[serde(rename = "isStudent")]
    is_student: bool,
    email:String,
    skills: Vec<String>,
    address:HashMap<String, String>,
    phone: Option<String>
}

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    // Temp saving path
    let path = std::env::temp_dir().join("test.json");

    // Json example
    let json_example = b"
        {
            \"name\":\"John Doe\",
            \"age\":30,
            \"isStudent\":false,
            \"email\":\"john.doe@example.com\",
            \"skills\":[\"JavaScript\",\"Python\",\"SQL\"],
            \"address\":{
                \"city\":\"New York\",
                \"country\":\"United States\"
            },
        \"phone\":null}
    ";

    // Save json example in temporary file
    fs::write(&path, json_example).unwrap();

    // Load json as untyped value 
    let dynamic_json = read_json::<Value>(&path).unwrap();

    // Access parts of the data by indexing with square brackets.
    println!("His name is {}. One of his skills is {}", dynamic_json["name"], dynamic_json["skills"][1]);

    // Load json as typed value
    let typed_json = read_json::<JsonTest>(&path).unwrap();

    dbg!(typed_json);

}