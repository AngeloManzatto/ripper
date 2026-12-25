//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use ripper::ripper::core::color::Color;

//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    let r = 123;
    let g = 43;
    let b = 255;
    let color_a = Color::new(r,g,b);

    println!("{}", color_a);

    let color_b = Color::from_hex("#3d4fff").unwrap();

    println!("{}", color_b);
}