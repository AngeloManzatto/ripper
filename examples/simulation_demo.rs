//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::convert::Infallible;
use std::sync::Arc;

use macroquad::prelude::*;

use ripper::ripper::actions::{
    ActionBinding, ActionCode, ActionIntent, ActionOutcomeStatus,
    ActionRejection, ActionRequest, ActionVocabulary,
};
use ripper::ripper::content::{Registry, RegistryDefs};
use ripper::ripper::content::defs::entity::EntityDef;
use ripper::ripper::content::defs::terrain::TerrainDef;
use ripper::ripper::content::sprite::SpriteCell;
use ripper::ripper::core::color::Color as RipperColor;
use ripper::ripper::core::grid::Grid;
use ripper::ripper::core::position::{Offset, Position};
use ripper::ripper::payload::Payload;

use ripper::ripper::render::frame::Frame;
use ripper::ripper::render::paint::paint_world_level;

use ripper::ripper::simulation::{SelectAll, Simulation};
use ripper::ripper::simulation::conflict::{
    RejectCompetingWrites, RejectNewOverlaps,
};
use ripper::ripper::simulation::movement_policy::{
    MovementPolicy, MovementPolicyDecision,
};
use ripper::ripper::simulation::native::NativePlanningError;
use ripper::ripper::simulation::systems::{
    ExecutableSystem, SystemImplementations, SystemPlanningContext,
};

use ripper::ripper::world::components::location::Location;
use ripper::ripper::world::ids::{EntityId, LevelId};
use ripper::ripper::world::level::Level;
use ripper::ripper::world::spatial::movement::MovementAssessment;
use ripper::ripper::world::world::World;

//-----------------------------------------------------
// Demo content
//-----------------------------------------------------

const LAYOUT: &str = concat!(
    "##############\n",
    "#............#\n",
    "#..##........#\n",
    "#............#\n",
    "#......##....#\n",
    "#......##....#\n",
    "#............#\n",
    "##############",
);

fn demo_terrain(
    name: &str,
    glyph: char,
    walkable: bool,
    fg: RipperColor,
    bg: RipperColor,
) -> TerrainDef {
    TerrainDef {
        id: name.to_owned(),
        glyph: Some(glyph),
        fg_color: fg,
        bg_color: bg,
        walkable,
        transparent: walkable,
    }
}

fn demo_entity(name: &str, glyph: char, color: RipperColor) -> EntityDef {
    EntityDef::new(
        name.to_owned(),
        1,
        Grid::new(
            1,
            1,
            SpriteCell {
                glyph: Some(glyph),
                fg_color: Some(color),
                bg_color: None,
            },
        ),
        Grid::new(1, 1, true),
    )
}

/// Constructs a small scenario using actual engine definitions and identities.
/// No content files or extra dependencies are needed for this example.
fn build_scenario() -> (Simulation, LevelId, [EntityId; 2]) {
    let registry = Arc::new(Registry::new(RegistryDefs {
        terrains: vec![
            demo_terrain(
                "base:empty", '.', true,
                RipperColor::new(62, 78, 83),
                RipperColor::new(21, 29, 35),
            ),
            demo_terrain(
                "base:wall", '#', false,
                RipperColor::new(148, 158, 168),
                RipperColor::new(55, 65, 75),
            ),
        ],
        entities: vec![
            demo_entity("demo:agent_a", 'A', RipperColor::new(93, 224, 233)),
            demo_entity("demo:agent_b", 'B', RipperColor::new(255, 183, 94)),
        ],
        ..Default::default()
    }));

    let a_def = registry.id_of::<EntityDef>("demo:agent_a").unwrap();
    let b_def = registry.id_of::<EntityDef>("demo:agent_b").unwrap();
    let level = Level::from_layout(LAYOUT, Arc::clone(&registry)).unwrap();

    let mut world = World::new(registry);
    let level_id = world.add_level(level).unwrap();
    let a = world.spawn_entity(a_def, Location::new(level_id, Position::new(3, 3))).unwrap();
    let b = world.spawn_entity(b_def, Location::new(level_id, Position::new(3, 5))).unwrap();

    (Simulation::new(world), level_id, [a, b])
}

//-----------------------------------------------------
// Demo action vocabulary
//-----------------------------------------------------

const WAIT: u8 = 0;
const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 3;
const RIGHT: u8 = 4;

fn demo_vocabulary() -> ActionVocabulary {
    ActionVocabulary::new([
        ActionBinding::new(ActionCode::new(WAIT), ActionIntent::Wait),
        ActionBinding::new(ActionCode::new(UP), ActionIntent::Move { offset: Offset::new(-1, 0) }),
        ActionBinding::new(ActionCode::new(DOWN), ActionIntent::Move { offset: Offset::new(1, 0) }),
        ActionBinding::new(ActionCode::new(LEFT), ActionIntent::Move { offset: Offset::new(0, -1) }),
        ActionBinding::new(ActionCode::new(RIGHT), ActionIntent::Move { offset: Offset::new(0, 1) }),
    ]).unwrap()
}

//-----------------------------------------------------
// Demo movement policy
//-----------------------------------------------------

/// Terrain cannot be traversed if it is not walkable.
/// Entity conflicts remain the responsibility of the simultaneous
/// spatial conflict resolver, not this policy.
struct DemoMovementPolicy;

impl MovementPolicy for DemoMovementPolicy {
    fn evaluate(
        &self,
        _world: &World,
        assessment: &MovementAssessment,
    ) -> MovementPolicyDecision {
        if assessment.destination.terrain_obstructions.is_empty() {
            MovementPolicyDecision::Permit
        } else {
            MovementPolicyDecision::Reject(ActionRejection::new(
                "demo:movement_policy",
                "demo:blocked_terrain",
                Payload::default(),
            ))
        }
    }
}

/// This scenario uses native actions and no scheduled custom systems.
type DemoSystem = dyn for<'a> ExecutableSystem<
    SystemPlanningContext<'a, NativePlanningError>,
    Infallible,
>;

//-----------------------------------------------------
// Keyboard controller
//-----------------------------------------------------

fn read_action() -> Option<u8> {
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        Some(UP)
    } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
        Some(DOWN)
    } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
        Some(LEFT)
    } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
        Some(RIGHT)
    } else if is_key_pressed(KeyCode::Space) {
        Some(WAIT)
    } else {
        None
    }
}

//-----------------------------------------------------
// Macroquad backend
//-----------------------------------------------------

fn display_color(color: RipperColor) -> Color {
    Color::from_rgba(color.r, color.g, color.b, 255)
}

/// Displays a frame already composed by RIPPER.
/// This backend does not decide entity locations or rendering order.
fn draw_frame(frame: &Frame, x: f32, y: f32, tile: f32) {
    let font_size = (tile * 0.72) as u16;

    for pos in frame.positions() {
        let cell = frame.get(pos).unwrap();
        let px = x + pos.col as f32 * tile;
        let py = y + pos.row as f32 * tile;

        draw_rectangle(px, py, tile, tile, display_color(cell.bg_color));

        let glyph = cell.glyph.to_string();
        let size = measure_text(&glyph, None, font_size, 1.0);
        draw_text(
            &glyph,
            px + (tile - size.width) / 2.0,
            py + (tile + size.height) / 2.0,
            f32::from(font_size),
            display_color(cell.fg_color),
        );
    }
}

//-----------------------------------------------------
// Main
//-----------------------------------------------------

#[macroquad::main("RIPPER - First simulation demo")]
async fn main() {
    request_new_screen_size(900.0, 660.0);

    let (mut simulation, level_id, actors) = build_scenario();
    let vocabulary = demo_vocabulary();
    let implementations = SystemImplementations::<DemoSystem>::new();

    // These are scenario policies, not engine laws.
    let write_policy = RejectCompetingWrites::new(ActionRejection::new(
        "demo:write_policy", "demo:competing_write", Payload::default(),
    ));
    let spatial_policy = RejectNewOverlaps::new(ActionRejection::new(
        "demo:spatial_policy", "demo:solid_overlap", Payload::default(),
    ));

    let mut selected = 0usize;
    let mut automatic = true;
    let mut statuses = ["Ready".to_owned(), "Ready".to_owned()];
    let mut fatal_error = false;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // Changing controllers or redrawing does not advance simulation time.
        if is_key_pressed(KeyCode::Tab) {
            selected = 1 - selected;
        }
        if is_key_pressed(KeyCode::M) {
            automatic = !automatic;
        }

        if !fatal_error {
            if let Some(code) = read_action() {
                let other = 1 - selected;
                let mut commands = [WAIT; 2];
                commands[selected] = code;

                // The other controller blindly tries its fixed direction.
                // It does not inspect legal moves or predict outcomes.
                if automatic {
                    commands[other] = if other == 0 { RIGHT } else { LEFT };
                }

                // Submit both intentions BEFORE advancing the world.
                let submissions = [
                    simulation.submit_action(ActionRequest::new(
                        actors[0], ActionCode::new(commands[0]),
                    )),
                    simulation.submit_action(ActionRequest::new(
                        actors[1], ActionCode::new(commands[1]),
                    )),
                ];

                match submissions {
                    [Ok(a), Ok(b)] => {
                        let attempt_ids = [a, b];

                        // ONE authoritative simulation tick.
                        match simulation.step(
                            &SelectAll,
                            &vocabulary,
                            &DemoMovementPolicy,
                            &implementations,
                            &write_policy,
                            &spatial_policy,
                        ) {
                            Ok(report) => {
                                statuses = ["No outcome".to_owned(), "No outcome".to_owned()];

                                for outcome in report.outcomes {
                                    // Associate reports with attempts, not iteration order.
                                    let id = match &outcome {
                                        Ok(attempt) => attempt.id(),
                                        Err(attempt) => attempt.id(),
                                    };

                                    if let Some(index) = attempt_ids.iter().position(|&x| x == id) {
                                        statuses[index] = match outcome {
                                            Ok(attempt) => match attempt.stage().status() {
                                                ActionOutcomeStatus::Completed => "Completed".to_owned(),
                                                ActionOutcomeStatus::Rejected(reason) => {
                                                    format!("Rejected: {}", reason.reason_code())
                                                }
                                            },
                                            Err(attempt) => {
                                                eprintln!("Attempt failed: {:?}", attempt.stage());
                                                "Planning failed (see console)".to_owned()
                                            }
                                        };
                                    }
                                }
                            }
                            Err(error) => {
                                eprintln!("Simulation step failed: {error:?}");
                                fatal_error = true;
                            }
                        }
                    }
                    other => {
                        eprintln!("Action submission failed: {other:?}");
                        fatal_error = true;
                    }
                }
            }
        }

        // Presentation observes the committed world; it never relocates entities.
        clear_background(Color::from_rgba(12, 18, 23, 255));
        draw_text("RIPPER", 24.0, 35.0, 30.0, WHITE);
        draw_text(
            &format!("Tick: {:?}   |   Controlling: {}", simulation.tick(), ["A", "B"][selected]),
            24.0, 65.0, 22.0, LIGHTGRAY,
        );

        let frame = paint_world_level(simulation.world(), level_id).unwrap();
        let tile = ((screen_width() - 48.0) / frame.width() as f32)
            .min(44.0).max(12.0);
        let x = 24.0;
        let y = 90.0;
        draw_frame(&frame, x, y, tile);

        // Selection is an external visual overlay, not an ECS component.
        if let Some(location) = simulation.world().get_component::<Location>(actors[selected]) {
            let pos = location.position();
            draw_rectangle_lines(
                x + pos.col as f32 * tile,
                y + pos.row as f32 * tile,
                tile, tile, 2.0, WHITE,
            );
        }

        let bottom = y + frame.height() as f32 * tile;
        draw_text(&format!("A: {}", statuses[0]), x, bottom + 30.0, 21.0, SKYBLUE);
        draw_text(&format!("B: {}", statuses[1]), x, bottom + 57.0, 21.0, ORANGE);
        draw_text("Arrows / WASD: move   Space: wait   Tab: switch agent", x, bottom + 96.0, 19.0, LIGHTGRAY);
        draw_text(
            if automatic {
                "M: autonomous other agent ON   |   Esc: quit"
            } else {
                "M: autonomous other agent OFF (wait)   |   Esc: quit"
            },
            x, bottom + 124.0, 19.0, LIGHTGRAY,
        );
        if fatal_error {
            draw_text("Simulation stopped. See console for details.", x, bottom + 156.0, 20.0, RED);
        }

        next_frame().await;
    }
}
