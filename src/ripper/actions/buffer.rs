//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::ActionRequest;

//-----------------------------------------------------
// ActionRequestBuffer
//-----------------------------------------------------

/// Collects action requests before simulation processing.
///
/// Preserves submission order and allows repeated
/// requests, including multiple requests from the
/// same runtime entity.
///
/// Submission order does not imply execution priority.
///
/// Does not resolve, authorize, schedule or execute
/// the collected requests.
#[derive(Debug, Default)]
pub struct ActionRequestBuffer {
    requests: Vec<ActionRequest>,
}

//-----------------------------------------------------
// ActionRequestBuffer impl
//-----------------------------------------------------

impl ActionRequestBuffer {
    /// Creates an empty action request buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of collected requests.
    pub fn len(&self) -> usize {
        self.requests.len()
    }

    /// Returns whether the buffer contains no requests.
    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    /// Appends an action request to the collection.
    ///
    /// Does not validate or deduplicate the request.
    pub fn push(&mut self, request: ActionRequest) {
        self.requests.push(request);
    }

    /// Returns the collected requests in submission order
    /// without consuming them.
    pub fn as_slice(&self) -> &[ActionRequest] {
        &self.requests
    }

    /// Extracts all collected requests in submission order,
    /// leaving the buffer empty.
    pub fn take_all(&mut self) -> Vec<ActionRequest> {
        std::mem::take(&mut self.requests)
    }
}
