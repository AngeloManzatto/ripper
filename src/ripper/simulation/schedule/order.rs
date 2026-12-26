//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use std::collections::{
    BTreeMap,
    BTreeSet,
};

use super::{
    SystemKey,
    SystemCatalog,
};

//-----------------------------------------------------
// ScheduleOrderError
//-----------------------------------------------------

/// Describes why a valid system execution order
/// could not be established.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleOrderError {
    CyclicDependencies {
        blocked: Vec<SystemKey>,
    },
}

//-----------------------------------------------------
// Topological order
//-----------------------------------------------------

/// Calculates a deterministic topological execution
/// order using Kahn's algorithm.
///
/// Systems with no remaining dependencies are selected
/// in lexical system key order.
pub fn topological_order(
    catalog: &SystemCatalog,
) -> Result<Vec<SystemKey>, ScheduleOrderError> {
    let mut remaining: BTreeMap<SystemKey, usize> =
        BTreeMap::new();

    let mut dependents: BTreeMap<SystemKey, Vec<SystemKey>> =
        BTreeMap::new();

    // Count dependencies and construct reverse links.
    for descriptor in catalog.iter() {
        remaining.insert(
            descriptor.key().clone(),
            descriptor.dependencies().len(),
        );

        for dependency in descriptor.dependencies() {
            dependents
                .entry(dependency.clone())
                .or_default()
                .push(descriptor.key().clone());
        }
    }

    // Collect systems that have no prerequisites.
    let mut ready: BTreeSet<SystemKey> = remaining
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(key, _)| key.clone())
        .collect();

    let mut order = Vec::with_capacity(catalog.len());

    // Process systems in dependency-compatible order.
    while let Some(key) = ready.pop_first() {
        if let Some(children) = dependents.get(&key) {
            for child in children {
                let count = remaining
                    .get_mut(child)
                    .expect(
                        "validated system must have dependency count"
                    );

                *count -= 1;

                if *count == 0 {
                    ready.insert(child.clone());
                }
            }
        }

        order.push(key);
    }

    // Unprocessed systems indicate a cyclic dependency.
    if order.len() != catalog.len() {
        let blocked = remaining
            .into_iter()
            .filter_map(|(key, count)| {
                (count > 0).then_some(key)
            })
            .collect();

        return Err(
            ScheduleOrderError::CyclicDependencies {
                blocked,
            }
        );
    }

    Ok(order)
}