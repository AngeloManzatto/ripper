//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::sync::Arc;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use super::value::RuntimeValue;

//-----------------------------------------------------
// PayloadError
//-----------------------------------------------------

/// Errors encountered during payload construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadError {
    DuplicateField(String),
}

//-----------------------------------------------------
// Payload
//-----------------------------------------------------

/// An immutable collection of named runtime values.
///
/// A payload guarantees unique field names but does not
/// guarantee compatibility with a particular schema.
//-----------------------------------------------------
// Payload
//-----------------------------------------------------

/// An immutable collection of named runtime values.
///
/// A payload guarantees unique field names but does not
/// guarantee compatibility with a particular schema.
///
/// Cloned payloads share their underlying immutable data.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Payload {
    fields: Arc<BTreeMap<String, RuntimeValue>>,
}

//-----------------------------------------------------
// Payload impl
//-----------------------------------------------------

impl Payload {
    /// Constructs a payload from named runtime values.
    ///
    /// Duplicate field names are rejected rather than
    /// silently replacing an existing value.
    pub fn new<N>(
        fields: impl IntoIterator<Item = (N, RuntimeValue)>,
    ) -> Result<Self, PayloadError>
    where
        N: Into<String>,
    {
        let mut data = BTreeMap::new();

        for (name, value) in fields {
            match data.entry(name.into()) {
                Entry::Vacant(entry) => {
                    entry.insert(value);
                }

                Entry::Occupied(entry) => {
                    return Err(
                        PayloadError::DuplicateField(
                            entry.key().clone()
                        )
                    );
                }
            }
        }

        Ok(Self {
            fields: Arc::new(data),
        })
    }

    /// Returns the value associated with a field name.
    pub fn get(&self, name: &str) -> Option<&RuntimeValue> {
        self.fields.get(name)
    }

    /// Returns whether a named field exists.
    pub fn contains_field(&self, name: &str) -> bool {
        self.fields.contains_key(name)
    }

    /// Returns the number of fields.
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// Returns whether the payload contains no fields.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// Iterates over fields in ascending name order.
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (&str, &RuntimeValue)> + '_ {
        self.fields
            .iter()
            .map(|(name, value)| (name.as_str(), value))
    }
}