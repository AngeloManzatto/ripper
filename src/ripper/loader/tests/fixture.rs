//-----------------------------------------------------
// JSON files: terrain
//-----------------------------------------------------

pub const WALL: &str = r##"{
        "glyph":"#",
        "fg_color":"#c8c8c8",
        "bg_color":"#303030",
        "walkable":false,
        "transparent":false
    }"##;

pub const EMPTY: &str = r##"{
        "glyph":".",
        "fg_color":"#404040",
        "bg_color":"#101010",
        "walkable":true,
        "transparent":true
    }"##;

pub const SNOW: &str = r##"{
        "glyph":"*",
        "fg_color":"#ffffff",
        "bg_color":"#a0b8d0",
        "walkable":true,
        "transparent":true
    }"##;

pub const EVENT: &str = r#"
{
    "format_version": 1,
    "fields": [
        {"name": "actor", "type": "entity_id"},
        {"name": "active", "type": "boolean"}
    ]
}
"#;

//-----------------------------------------------------
// JSON files: action
//-----------------------------------------------------

pub const ACTION: &str = r#"
{
    "format_version": 1,
    "fields": [
        {"name": "target", "type": "entity_id"},
        {"name": "amount", "type": "integer"}
    ]
}
"#;

//-----------------------------------------------------
// JSON files: sound
//-----------------------------------------------------

pub const BEEP: &str = r##"{
        "wave":"square",
        "frequency":440.0,
        "duration_ms":120,
        "volume":0.5
    }"##;

pub const CLICK: &str = r##"{
        "wave":"triangle",
        "frequency":880.0,
        "duration_ms":30,
        "volume":0.3
    }"##;

//-----------------------------------------------------
// JSON files: entity
//-----------------------------------------------------

pub const GOBLIN: &str = r##"{
        "render":{"layer":1,
        "palette":{
                "g":{
                    "glyph":"g",
                    "fg_color":"#6edc6e"
                }
            },
            "rows":["g"]
        },
        "collision":["x"]
    }"##;

pub const PLAYER: &str = r##"{
        "render":{
        "layer":1,
        "palette":{
            "s":"#f0c8a0","b":"#3a6fd8","l":"#2a4a99"
            },
            "rows":["ss","bl"]
        },
        "collision":["..","xx"]
    }"##;
