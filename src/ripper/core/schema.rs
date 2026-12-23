//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::BTreeMap;

//-----------------------------------------------------
// ValueType
//-----------------------------------------------------

/// Describes the expected type of a schema field.
///
/// Value types describe data requirements rather than
/// containing actual runtime values.
///
/// Shared by data-defined engine structures, including
/// event payloads and future action parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    Boolean,
    Integer,
    Text,
    EntityId,
    LevelId,
    Position,
    Location,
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

    /// Returns the field's expected value type.
    pub const fn value_type(&self) -> ValueType {
        self.value_type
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub fn new(fields: impl IntoIterator<Item = SchemaField>) -> Result<Self, PayloadSchemaError> {
        let mut entries = BTreeMap::new();

        for field in fields {
            let name = field.name().to_owned();

            if entries.insert(name.clone(), field.value_type()).is_some() {
                return Err(PayloadSchemaError::DuplicateField(name));
            }
        }

        Ok(Self { fields: entries })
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

    /// Returns the declared type of the specified field.
    ///
    /// Returns None if the field is not declared.
    pub fn field_type(&self, name: &str) -> Option<ValueType> {
        self.fields.get(name).copied()
    }

    /// Iterates over declared fields in ascending
    /// field-name order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, ValueType)> + '_ {
        self.fields
            .iter()
            .map(|(name, &value_type)| (name.as_str(), value_type))
    }
}
