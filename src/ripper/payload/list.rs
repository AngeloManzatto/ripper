//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::schema::ValueType;

use super::value::RuntimeValue;

//-----------------------------------------------------
// RuntimeListError
//-----------------------------------------------------

/// Errors encountered during runtime list construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeListError {
    TypeMismatch {
        index: usize,
        expected: ValueType,
        actual: ValueType,
    },
}

//-----------------------------------------------------
// RuntimeList
//-----------------------------------------------------

/// An immutable, ordered collection of runtime values.
///
/// Every element matches the declared element type,
/// including when the element type is itself a list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RuntimeList {
    element_type: ValueType,
    values: Vec<RuntimeValue>,
}

//-----------------------------------------------------
// RuntimeList impl
//-----------------------------------------------------

impl RuntimeList {
    /// Constructs a list, rejecting incompatible elements.
    pub fn new(
        element_type: ValueType,
        values: Vec<RuntimeValue>,
    ) -> Result<Self, RuntimeListError> {
        for (index, value) in values.iter().enumerate() {
            if !value.matches_type(&element_type) {
                return Err(RuntimeListError::TypeMismatch {
                    index,
                    expected: element_type.clone(),
                    actual: value.value_type(),
                });
            }
        }

        Ok(Self {
            element_type,
            values,
        })
    }

    /// Returns the declared type of each element.
    pub fn element_type(&self) -> &ValueType {
        &self.element_type
    }

    /// Returns the complete list type descriptor.
    pub fn value_type(&self) -> ValueType {
        ValueType::list(self.element_type.clone())
    }

    /// Returns the element at the given index.
    pub fn get(&self, index: usize) -> Option<&RuntimeValue> {
        self.values.get(index)
    }

    /// Returns all elements in their original order.
    pub fn as_slice(&self) -> &[RuntimeValue] {
        &self.values
    }

    /// Returns the number of elements.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns whether the list contains no elements.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}