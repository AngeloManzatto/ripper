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
