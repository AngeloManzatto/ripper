//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use macroquad::prelude::*;

//-----------------------------------------------------
// Globals
//-----------------------------------------------------

const MIN_X: i32 = 0;
const MAX_X: i32 = 9;
const FRAME_SECONDS: f64 = 0.15;

//-----------------------------------------------------
// Rejected
//-----------------------------------------------------

/// Why an action did nothing.
#[derive(Debug, PartialEq, Eq)]
enum Rejected {
    NotInActionSpace,
    OutOfBounds,
}

//-----------------------------------------------------
// Action
//-----------------------------------------------------

/// What can be asked of the world in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Wait,
    Left,
    Right,
}

//-----------------------------------------------------
// State
//-----------------------------------------------------

#[derive(Debug)]
struct State {
    ticks: u32,
    turn: usize,
    actors: Vec<Actor>,
}

//-----------------------------------------------------
// Actor
//-----------------------------------------------------

#[derive(Debug)]
struct Actor {
    x: i32,
    controller: Controller,
    actions: Vec<Action>,
}

//-----------------------------------------------------
// Controller
//-----------------------------------------------------

/// Who decides what an actor does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Controller {
    Keyboard,
    Walker,
}

//-----------------------------------------------------
// Event
//-----------------------------------------------------

/// What happened in the world during one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Waited { who: usize },
    Moved { who: usize, from: i32, to: i32 },
}

//-----------------------------------------------------
// Frame
//-----------------------------------------------------

/// One picture of the world: one character per cell.
type Frame = Vec<char>;

/// Draws the world as it is now. It only reads the state.
fn render_frame(state: &State) -> Frame {
    let width = (MAX_X - MIN_X + 1) as usize;
    let mut frame = vec!['.'; width];

    for (index, actor) in state.actors.iter().enumerate() {
        let column = (actor.x - MIN_X) as usize;
        frame[column] = char::from_digit(index as u32, 10).unwrap_or('?');
    }

    frame
}

/// The pictures that show one tick to a viewer: 1 to N frames for one timestep.
/// With a single event per tick the final state is right for every frame;
/// several events in one tick would need the intermediate states.
fn frames_of(state: &State, events: &[Event]) -> Vec<Frame> {
    let mut frames = Vec::new();

    for event in events {
        if let Event::Moved { from, to, .. } = event {
            let mut motion = render_frame(state);
            motion[(to - MIN_X) as usize] = if to > from { '>' } else { '<' };
            frames.push(motion);
        }
    }

    frames.push(render_frame(state));
    frames
}

/// Draws one frame as a row of characters.
fn draw_frame(frame: &Frame, y: f32, size: f32, color: Color) {
    for (column, cell) in frame.iter().enumerate() {
        draw_text(
            &cell.to_string(),
            20.0 + column as f32 * 40.0,
            y,
            size,
            color,
        );
    }
}

//-----------------------------------------------------
// Input
//-----------------------------------------------------

/// The action the keyboard asks for right now, or `None` if no key went down.
fn read_action() -> Option<Action> {
    if is_key_pressed(KeyCode::Left) {
        Some(Action::Left)
    } else if is_key_pressed(KeyCode::Right) {
        Some(Action::Right)
    } else if is_key_pressed(KeyCode::Space) {
        Some(Action::Wait)
    } else {
        None
    }
}

//-----------------------------------------------------
// Decision
//-----------------------------------------------------

/// What this controller wants to do now, or `None` if it has not decided yet.
/// Machine controllers choose among the legal actions; a human may try anything.
fn decide(controller: Controller, legal: &[Action]) -> Option<Action> {
    match controller {
        Controller::Keyboard => read_action(),
        Controller::Walker => {
            if legal.contains(&Action::Right) {
                Some(Action::Right)
            } else {
                Some(Action::Wait)
            }
        }
    }
}

//-----------------------------------------------------
// Swap keyboard
//-----------------------------------------------------

/// Hands the keyboard to the next actor. The one that had it becomes a walker.
fn swap_keyboard(state: &mut State) {
    let holder = state
        .actors
        .iter()
        .position(|actor| actor.controller == Controller::Keyboard);

    if let Some(current) = holder {
        let next = (current + 1) % state.actors.len();
        state.actors[current].controller = Controller::Walker;
        state.actors[next].controller = Controller::Keyboard;
    }
}

//-----------------------------------------------------
// Rules
//-----------------------------------------------------

/// How far an action moves the actor along x.
fn delta(action: Action) -> i32 {
    match action {
        Action::Wait => 0,
        Action::Left => -1,
        Action::Right => 1,
    }
}

/// Can the actor whose turn it is do this now?
fn check(state: &State, action: Action) -> Result<(), Rejected> {
    let actor = &state.actors[state.turn];

    if !actor.actions.contains(&action) {
        return Err(Rejected::NotInActionSpace);
    }

    let target = actor.x + delta(action);
    if !(MIN_X..=MAX_X).contains(&target) {
        return Err(Rejected::OutOfBounds);
    }

    Ok(())
}

/// What the actor whose turn it is may do right now.
fn legal_actions(state: &State) -> Vec<Action> {
    state.actors[state.turn]
        .actions
        .iter()
        .copied()
        .filter(|&action| check(state, action).is_ok())
        .collect()
}

//-----------------------------------------------------
// Update
//-----------------------------------------------------

/// One tick for the actor whose turn it is. A rejected action changes nothing.
/// On success, returns what happened.
fn update(state: &mut State, action: Action) -> Result<Vec<Event>, Rejected> {
    check(state, action)?;

    let who = state.turn;
    let from = state.actors[who].x;
    let to = from + delta(action);

    state.ticks += 1;
    state.actors[who].x = to;
    state.turn = (state.turn + 1) % state.actors.len();

    let event = if from == to {
        Event::Waited { who }
    } else {
        Event::Moved { who, from, to }
    };
    Ok(vec![event])
}

//-----------------------------------------------------
// Main
//-----------------------------------------------------

#[macroquad::main("loop demo")]
async fn main() {
    request_new_screen_size(800.0, 760.0);

    let mut state = State {
        ticks: 0,
        turn: 0,
        actors: vec![
            Actor {
                x: 0,
                controller: Controller::Keyboard,
                actions: vec![Action::Wait, Action::Left, Action::Right],
            },
            Actor {
                x: 5,
                controller: Controller::Walker,
                actions: vec![Action::Wait, Action::Right],
            },
        ],
    };

    let mut log: Vec<String> = Vec::new();
    let mut notice = String::new();
    let mut last_frames: Vec<Frame> = Vec::new();
    let mut animation: Vec<Frame> = Vec::new();
    let mut frame_index = 0;
    let mut last_change = get_time();

    loop {
        // Exit game on ESC
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::Tab) {
            swap_keyboard(&mut state);
        }

        // The picture catches up with the world before anyone acts again
        if !animation.is_empty() && get_time() - last_change >= FRAME_SECONDS {
            frame_index += 1;
            last_change = get_time();
            if frame_index >= animation.len() {
                animation.clear();
                frame_index = 0;
            }
        }

        // 1. input: ask the controller of the actor whose turn it is
        let controller = state.actors[state.turn].controller;
        let legal = legal_actions(&state);

        // 2. update: only when the last tick has finished playing
        if animation.is_empty() {
            if let Some(action) = decide(controller, &legal) {
                match update(&mut state, action) {
                    Ok(events) => {
                        notice = String::new();

                        let frames = frames_of(&state, &events);
                        last_frames.extend(frames.clone());
                        while last_frames.len() > 4 {
                            last_frames.remove(0);
                        }
                        animation = frames;
                        frame_index = 0;
                        last_change = get_time();

                        for event in events {
                            log.push(format!("tick {}: {event:?}", state.ticks));
                        }
                        if log.len() > 5 {
                            log.remove(0);
                        }
                    }
                    Err(rejected) => {
                        notice = format!("rejected: {action:?} ({rejected:?})");
                    }
                }
            }
        }

        // 3. render
        clear_background(BLACK);

        draw_text(&format!("ticks {}", state.ticks), 20.0, 60.0, 40.0, WHITE);

        for (index, actor) in state.actors.iter().enumerate() {
            let y = 100.0 + index as f32 * 40.0;
            let mark = if index == state.turn { ">" } else { " " };

            draw_text(
                &format!(
                    "{mark} actor {index}: x {} ({:?})",
                    actor.x, actor.controller
                ),
                20.0,
                y,
                40.0,
                WHITE,
            );
        }

        draw_text(&notice, 20.0, 200.0, 40.0, RED);

        draw_text(
            &format!("legal: {:?}", legal_actions(&state)),
            20.0,
            240.0,
            40.0,
            WHITE,
        );

        for (index, line) in log.iter().enumerate() {
            draw_text(line, 20.0, 290.0 + index as f32 * 30.0, 28.0, GREEN);
        }

        let shown = if animation.is_empty() {
            render_frame(&state)
        } else {
            animation[frame_index].clone()
        };
        draw_frame(&shown, 460.0, 40.0, YELLOW);

        draw_text("last frames:", 20.0, 500.0, 24.0, GRAY);
        for (index, shown) in last_frames.iter().enumerate() {
            draw_frame(shown, 535.0 + index as f32 * 32.0, 30.0, SKYBLUE);
        }

        next_frame().await;
    }
}
