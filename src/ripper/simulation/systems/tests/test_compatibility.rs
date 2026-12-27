//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::{
    BoundSystemSchedule,
    ExecutableSystem,
    ScheduleCompatibilityError,
    SystemImplementations,
};

use super::super::super::schedule::{
    SystemCatalog,
    SystemDescriptor,
    SystemKey,
    SystemSchedule,
};

//-----------------------------------------------------
// Test system implementations
//-----------------------------------------------------

type TestSystems = SystemImplementations<
    dyn ExecutableSystem<Vec<i32>, ()>,
>;

//-----------------------------------------------------
// Helpers
//-----------------------------------------------------

fn create_schedule(
    descriptors: impl IntoIterator<Item = SystemDescriptor>,
) -> SystemSchedule {
    let catalog = SystemCatalog::new(
        descriptors,
    )
    .unwrap();

    SystemSchedule::new(catalog).unwrap()
}

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn compatible_schedule_preserves_execution_order() {
    let first = SystemKey::new("test:z_first").unwrap();

    let second = SystemKey::new("test:a_second").unwrap();

    let schedule = create_schedule([
        SystemDescriptor::new(
            second.clone(),
            [first.clone()],
        ),

        SystemDescriptor::new(
            first.clone(),
            [],
        ),
    ]);

    let mut systems = TestSystems::new();

    systems
        .register(
            second.clone(),
            Box::new(|context: &mut Vec<i32>| {
                context.push(2);

                Ok(())
            }),
        )
        .unwrap();

    systems
        .register(
            first.clone(),
            Box::new(|context: &mut Vec<i32>| {
                context.push(1);

                Ok(())
            }),
        )
        .unwrap();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &systems,
    )
    .unwrap();

    assert_eq!(bound.len(), 2);

    let keys: Vec<_> = bound
        .iter()
        .map(|(key, _)| key.clone())
        .collect();

    assert_eq!(keys, vec![first, second]);

    let mut context = Vec::new();

    for (_, system) in bound.iter() {
        system.execute(&mut context).unwrap();
    }

    assert_eq!(context, vec![1, 2]);
}

#[test]
fn incompatible_schedule_reports_all_missing_implementations() {
    let first = SystemKey::new("test:z_first").unwrap();

    let second = SystemKey::new("test:a_second").unwrap();

    let schedule = create_schedule([
        SystemDescriptor::new(
            second.clone(),
            [first.clone()],
        ),

        SystemDescriptor::new(
            first.clone(),
            [],
        ),
    ]);

    let systems = TestSystems::new();

    let result = BoundSystemSchedule::new(
        &schedule,
        &systems,
    );

    let error = result.err().unwrap();

    assert_eq!(
        error,
        ScheduleCompatibilityError::MissingImplementations {
            keys: vec![first, second],
        },
    );
}

#[test]
fn compatible_schedule_allows_unscheduled_implementations() {
    let scheduled = SystemKey::new("test:scheduled").unwrap();

    let unused = SystemKey::new("test:unused").unwrap();

    let schedule = create_schedule([
        SystemDescriptor::new(
            scheduled.clone(),
            [],
        ),
    ]);

    let mut systems = TestSystems::new();

    systems
        .register(
            scheduled.clone(),
            Box::new(|_: &mut Vec<i32>| Ok(())),
        )
        .unwrap();

    systems
        .register(
            unused,
            Box::new(|_: &mut Vec<i32>| Ok(())),
        )
        .unwrap();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &systems,
    )
    .unwrap();

    assert_eq!(systems.len(), 2);
    assert_eq!(bound.len(), 1);

    let keys: Vec<_> = bound
        .iter()
        .map(|(key, _)| key.clone())
        .collect();

    assert_eq!(keys, vec![scheduled]);
}

#[test]
fn empty_schedule_is_compatible_with_empty_implementations() {
    let schedule = SystemSchedule::default();

    let systems = TestSystems::new();

    let bound = BoundSystemSchedule::new(
        &schedule,
        &systems,
    )
    .unwrap();

    assert!(bound.is_empty());
    assert_eq!(bound.len(), 0);
    assert_eq!(bound.iter().count(), 0);
}