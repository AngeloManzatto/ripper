//-----------------------------------------------------
// Libraries
//-----------------------------------------------------


//-----------------------------------------------------
// Main
//-----------------------------------------------------

use std::str::FromStr;

/******************************************************
Objective: 

Create a program that processes all integers from 1 to 10, inclusive.
For each number, calculate its square and determine whether the original number is even or odd.

Requirements

- Use a for loop.
- Do not hardcode the results.
- Do not use a vector or an array.
- Do not use external libraries.
- Calculate all three summary values during the loop.

1 -> 1 (odd)
2 -> 4 (even)
3 -> 9 (odd)
4 -> 16 (even)
5 -> 25 (odd)
6 -> 36 (even)
7 -> 49 (odd)
8 -> 64 (even)
9 -> 81 (odd)
10 -> 100 (even)

Sum of squares: 385
Even numbers: 5
Odd numbers: 5
******************************************************/
fn challenge_01() {

    let mut sum_squares = 0;
    let mut even_numbers = 0;
    let mut odd_numbers = 0;
    
    for i in 1..=10 {

        let square = i * i;
        let parity = match i % 2 {
            0 => {even_numbers +=1; "even"},
            1 => {odd_numbers +=1; "odd"},
             _ => "Unknown"
        };

        sum_squares += square;

        println!("{i} -> {square} ({parity})");

    }

    println!("Sum of squares: {sum_squares}");
    println!("Even numbers: {even_numbers}");
    println!("Odd numbers: {odd_numbers}");

}

/******************************************************
Challenge 002 — Functions, expressions and return values

This challenge will introduce a concept that is extensively used throughout RIPPER: separating 
computation from presentation.

Objective
Imagine that we are developing a very simple combat system for a game.

An attacker has an attack power, and a defender has a defense value.

The damage is calculated as:
\[
\text{damage}=\max(0,\text{attack}-\text{defense})
\]

The defender's remaining health is calculated as:
\[
\text{remaining health}=\max(0,\text{health}-\text{damage})
\]

Required functions
Implement the following three functions:

Function                    | Responsibility
calculate_damage            | Calculate the effective damage
calculate_remaining_health	| Calculate the remaining health
is_alive                    | Determine whether an entity is alive

You must decide the parameter types and return types yourself.

Requirements
- Do not use structs, enums or collections yet.
- Do not use mutable variables.
- Do not use the return keyword.
- Do not print anything inside the three computational functions.
- Use assert_eq! to validate all five scenarios.
- Call the functions from challenge_02().

******************************************************/

//-----------------------------------------------------
// Calculate damage
//-----------------------------------------------------

fn calculate_damage(attack: i32, defense:i32) -> i32
{
    (attack - defense).max(0)
}

//-----------------------------------------------------
// Calculate remaining health
//-----------------------------------------------------

// Your function
fn calculate_remaining_health(health: i32, damage: i32) -> i32
{
    (health - damage).max(0)
}

//-----------------------------------------------------
// Is alive
//-----------------------------------------------------

fn is_alive(health: i32) -> bool 
{
    health > 0
}

// Your function

//-----------------------------------------------------
// Challenge 02
//-----------------------------------------------------

fn challenge_02() {

    // Test scenarios
    // Attack | Defense| Initial health| Expected damage| Remaining health| Alive
    // 30	    10	     100	         20	              80	            true
    // 10	    30	     100	         0	              100	            true
    // 100	    20	     50	             80	              0	                false
    // 50	    0	     50	             50	              0	                false
    // 0	    0	     100	         0	              100	            true

    let examples = vec![
        (30,	    10,	     100,	         20	,              80	,            true),
        (10,	    30,	     100,	         0,	              100	,            true),
        (100,	    20,	     50	,             80,	              0	,                false),
        (50,	    0,	     50	,             50,	              0,                false),
        (0,	    0,	     100,	         0	 ,             100,	            true)

    ];

    for (attack, 
         defense, 
         initial_health, 
         expected_damage, 
         remaning_health, 
         check_alive) in examples {

        let damage = calculate_damage(attack, defense);
        let health = calculate_remaining_health(initial_health, damage);
        let alive = is_alive(health);

        assert_eq!(damage, expected_damage);
        assert_eq!(health, remaning_health);
        assert_eq!(alive, check_alive);

    }

}

/******************************************************
Challenge 003 — Ownership and borrowing

Now we are entering one of the most important subjects for understanding RIPPER.

Unlike the previous challenges, this one is not primarily about solving a mathematical problem. 
It is about understanding how Rust manages data.

Objective

Implement five functions that manipulate strings using different ownership and borrowing mechanisms.

We will use String because, unlike i32, it does not implement the Copy trait.

Function specifications

Function        | Expected behavior
create_name	    | Create and return an owned string
name_length	    | Read a string without taking ownership
rename	        | Modify an existing string through a mutable reference
duplicate_name	| Create an independent copy of a string
consume_name	| Take ownership of a string and return its length

******************************************************/

//-----------------------------------------------------
// Create name
//-----------------------------------------------------

fn create_name(name: &str) -> String {
    String::from_str(name).unwrap()
}

//-----------------------------------------------------
// Name length
//-----------------------------------------------------

fn name_length(name: &str) -> usize {
    name.len()
}

//-----------------------------------------------------
// Rename
//-----------------------------------------------------

fn rename(name: &mut String, new_name: &str) {
    name.clear();
    name.push_str(new_name);
}

//-----------------------------------------------------
// Duplicate name
//-----------------------------------------------------

fn duplicate_name(name: &str) -> String {
    String::from(name)
}

//-----------------------------------------------------
// Consume name
//-----------------------------------------------------

fn consume_name(name: String) -> usize {
    name.len()
}

//-----------------------------------------------------
// Challenge 03
//-----------------------------------------------------

fn challenge_03() {

    // Test 01 - Create an owned string
    let mut name = create_name("RIPPER");

    assert_eq!(name, "RIPPER");

    println!("Test 01 passed");

    // Test 02 - Immutable borrowing
    let length = name_length(&name);

    assert_eq!(length, 6);
    assert_eq!(name, "RIPPER");

    println!("Test 02 passed");

    // Test 03 - Mutable borrowing
    rename(&mut name, "Alien");

    assert_eq!(name, "Alien");

    println!("Test 03 passed");

    // Test 04 - Independent ownership
    let duplicate = duplicate_name(&name);

    assert_eq!(duplicate, "Alien");

    rename(&mut name, "Predator");

    assert_eq!(name, "Predator");
    assert_eq!(duplicate, "Alien");

    println!("Test 04 passed");

    // Test 05 - Ownership transfer
    let length = consume_name(name);

    assert_eq!(length, 8);

    println!("Test 05 passed");

    // Test 06 - Empty string
    let empty = create_name("");

    assert_eq!(name_length(&empty), 0);
    assert_eq!(duplicate_name(&empty), "");
    assert_eq!(consume_name(empty), 0);

    println!("Test 06 passed");

    println!("Challenge 003: All tests passed!");

}

/// Variables, types and mutability
fn main() {
    
    challenge_01();
    challenge_02();
    challenge_03();

}