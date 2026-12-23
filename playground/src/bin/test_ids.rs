//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use ripper::ripper::content::ids::EntityDefId;

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {
    let first = EntityDefId::new(0);
    let second = EntityDefId::new(42);
    
    println!("First ID: {first:?}");
    println!("Second ID: {second:?}");

    println!("Same ID? {}", first == second);

    dbg!(first);
    dbg!(second);
}