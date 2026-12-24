//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::list::RuntimeList;
use crate::ripper::core::schema::ValueType;
use crate::ripper::core::position::Position;

use crate::ripper::world::ids::{EntityId, LevelId};
use crate::ripper::world::components::location::Location;

//-----------------------------------------------------
// RuntimeValue
//-----------------------------------------------------

/// A strongly typed value carried by runtime payloads.
///
/// Represents data independently of gameplay rules,
/// entity liveness or simulation state.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RuntimeValue {
    Boolean(bool),
    Integer(i64),
    Text(String),
    EntityId(EntityId),
    LevelId(LevelId),
    Position(Position),
    Location(Location),
    List(RuntimeList),
}

//-----------------------------------------------------
// RuntimeValue impl
//-----------------------------------------------------

impl RuntimeValue {
    /// Returns the schema type associated with this value.
    pub fn value_type(&self) -> ValueType {
        match self {
            Self::Boolean(_) => ValueType::Boolean,
            Self::Integer(_) => ValueType::Integer,
            Self::Text(_) => ValueType::Text,
            Self::EntityId(_) => ValueType::EntityId,
            Self::LevelId(_) => ValueType::LevelId,
            Self::Position(_) => ValueType::Position,
            Self::Location(_) => ValueType::Location,
            Self::List(list) => list.value_type(),
        }
    }

    /// Checks compatibility with a declared schema type.
    ///
    /// List descriptors are compared without cloning them.
    pub fn matches_type(&self, expected: &ValueType) -> bool {
        match self {
            Self::List(list) => {
                match expected {
                    ValueType::List(element) => {
                        list.element_type() == element.as_ref()
                    }

                    _ => false,
                }
            }

            _ => &self.value_type() == expected,
        }
    }
}

