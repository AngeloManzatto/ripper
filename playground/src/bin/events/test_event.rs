//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use ripper::ripper::content::defs::event::EventDef;
use ripper::ripper::core::schema::{PayloadSchema, SchemaField, ValueType};

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    // Schema fields
    let fields = vec![
        SchemaField::new("action", ValueType::Boolean).unwrap()
    ];

    // Schema
    let id = "base:activate".to_string();
    let schema = PayloadSchema::new(fields).unwrap();

    let event = EventDef::new(id, schema);

    println!("{:?}", event);
   

}