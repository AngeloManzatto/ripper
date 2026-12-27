//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use super::super::{
    ExecutableSystem,
    SystemImplementations,
};

use super::super::super::schedule::SystemKey;

//-----------------------------------------------------
// Test system
//-----------------------------------------------------

struct AppendValue(i32);

impl ExecutableSystem<Vec<i32>, ()> for AppendValue {
    fn execute(
        &self,
        context: &mut Vec<i32>,
    ) -> Result<(), ()> {
        context.push(self.0);

        Ok(())
    }
}

//-----------------------------------------------------
// Test system implementations
//-----------------------------------------------------

type TestSystems = SystemImplementations<
    dyn ExecutableSystem<Vec<i32>, ()>,
>;

//-----------------------------------------------------
// Tests
//-----------------------------------------------------

#[test]
fn system_implementations_start_empty() {
    let systems = TestSystems::new();

    let key = SystemKey::new("test:movement").unwrap();

    assert!(systems.is_empty());
    assert_eq!(systems.len(), 0);

    assert!(!systems.contains(&key));
    assert!(systems.get(&key).is_none());
}

#[test]
fn system_implementations_retrieve_registered_behavior() {
    let mut systems = TestSystems::new();

    let key = SystemKey::new("test:append").unwrap();

    systems
        .register(
            key.clone(),
            Box::new(AppendValue(42)),
        )
        .unwrap();

    assert!(systems.contains(&key));
    assert_eq!(systems.len(), 1);

    let system = systems.get(&key).unwrap();

    let mut context = Vec::new();

    system.execute(&mut context).unwrap();

    assert_eq!(context, vec![42]);
}

#[test]
fn duplicate_system_registration_preserves_implementations() {
    let mut systems = TestSystems::new();

    let key = SystemKey::new("test:append").unwrap();

    systems
        .register(
            key.clone(),
            Box::new(AppendValue(10)),
        )
        .unwrap();

    let failure = systems
        .register(
            key.clone(),
            Box::new(AppendValue(20)),
        )
        .unwrap_err();

    assert_eq!(failure.key, key);
    assert_eq!(systems.len(), 1);

    let mut original_context = Vec::new();

    systems
        .get(&key)
        .unwrap()
        .execute(&mut original_context)
        .unwrap();

    assert_eq!(original_context, vec![10]);

    let mut rejected_context = Vec::new();

    failure
        .implementation
        .execute(&mut rejected_context)
        .unwrap();

    assert_eq!(rejected_context, vec![20]);
}

#[test]
fn system_implementations_support_different_behaviors() {
    let mut systems = TestSystems::new();

    let first = SystemKey::new("test:first").unwrap();
    let second = SystemKey::new("test:second").unwrap();

    systems
        .register(
            second.clone(),
            Box::new(
                |context: &mut Vec<i32>| {
                    context.push(2);

                    Ok(())
                },
            ),
        )
        .unwrap();

    systems
        .register(
            first.clone(),
            Box::new(AppendValue(1)),
        )
        .unwrap();

    assert_eq!(systems.len(), 2);

    let keys: Vec<_> = systems.keys().cloned().collect();

    assert_eq!(
        keys,
        vec![first.clone(), second.clone()],
    );

    let mut context = Vec::new();

    systems
        .get(&first)
        .unwrap()
        .execute(&mut context)
        .unwrap();

    systems
        .get(&second)
        .unwrap()
        .execute(&mut context)
        .unwrap();

    assert_eq!(context, vec![1, 2]);
}