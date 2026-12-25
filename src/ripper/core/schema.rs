//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

//-----------------------------------------------------
// ValueType
//-----------------------------------------------------

/// Describes the type of a value declared in a schema.
///
/// Lists contain values of a common element type,
/// which may itself be another list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValueType {
    Boolean,
    Integer,
    Text,
    EntityId,
    LevelId,
    Position,
    Location,
    List(Box<ValueType>),
}

//-----------------------------------------------------
// ValueType impl
//-----------------------------------------------------

impl ValueType {
    /// Creates a list type with the given element type.
    pub fn list(element_type: ValueType) -> Self {
        Self::List(Box::new(element_type))
    }

    /// Returns the element type if this is a list type.
    pub fn element_type(&self) -> Option<&ValueType> {
        match self {
            Self::List(element) => Some(element.as_ref()),
            _ => None,
        }
    }
}

//-----------------------------------------------------
// SchemaFieldError
//-----------------------------------------------------

/// Indicates that a schema field declaration is invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaFieldError {
    /// The field name is not a valid identifier.
    InvalidName(String),
}

//-----------------------------------------------------
// SchemaField
//-----------------------------------------------------

/// Declares the name and expected value type of a
/// field within a schema.
///
/// Contains no actual runtime value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaField {
    name: String,
    value_type: ValueType,
}

//-----------------------------------------------------
// SchemaField impl
//-----------------------------------------------------

impl SchemaField {
    /// Creates a validated schema field declaration.
    ///
    /// Field names must begin with an ASCII letter or
    /// underscore, followed by ASCII letters, digits
    /// or underscores.
    ///
    /// Field names are case-sensitive.
    pub fn new(name: impl Into<String>, value_type: ValueType) -> Result<Self, SchemaFieldError> {
        let name = name.into();

        if !valid_field_name(&name) {
            return Err(SchemaFieldError::InvalidName(name));
        }

        Ok(Self { name, value_type })
    }

    /// Returns the field's declared name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the type declared by this schema field.
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

//-----------------------------------------------------
// Field name validation
//-----------------------------------------------------

/// Validates a field identifier without normalizing it.
fn valid_field_name(name: &str) -> bool {
    let mut chars = name.chars();

    let Some(first) = chars.next() else {
        return false;
    };

    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }

    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

//-----------------------------------------------------
// PayloadSchemaError
//-----------------------------------------------------

/// Indicates that a payload schema could not be
/// constructed successfully.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadSchemaError {
    /// A field name was declared more than once.
    DuplicateField(String),
}

//-----------------------------------------------------
// PayloadSchema
//-----------------------------------------------------

/// Describes the expected structure of a data payload.
///
/// Each field has a unique name and an associated
/// value type.
///
/// Fields are stored independently of runtime values
/// and support deterministic iteration by name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PayloadSchema {
    fields: BTreeMap<String, ValueType>,
}

//-----------------------------------------------------
// PayloadSchema impl
//-----------------------------------------------------

impl PayloadSchema {
    /// Constructs a schema from validated field
    /// declarations.
    ///
    /// Rejects duplicate field names regardless of
    /// whether their declared types are identical.
    pub fn new(
        fields: impl IntoIterator<Item = SchemaField>,
    ) -> Result<Self, PayloadSchemaError> {
        let mut validated = BTreeMap::new();

        for field in fields {
            let SchemaField { name, value_type } = field;

            match validated.entry(name) {
                Entry::Vacant(entry) => {
                    entry.insert(value_type);
                }

                Entry::Occupied(entry) => {
                    return Err(
                        PayloadSchemaError::DuplicateField(
                            entry.key().clone()
                        )
                    );
                }
            }
        }

        Ok(Self {
            fields: validated,
        })
    }
}

//-----------------------------------------------------
// PayloadSchema Queries
//-----------------------------------------------------

impl PayloadSchema {
    /// Returns the number of declared fields.
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// Returns whether the schema declares no fields.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// Returns the declared type of a named field.
    pub fn field_type(&self, name: &str) -> Option<&ValueType> {
        self.fields.get(name)
    }

    /// Iterates over field declarations in ascending name order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (&str, &ValueType)> + '_ {
        self.fields
            .iter()
            .map(|(name, value_type)| (name.as_str(), value_type))
    }
}
